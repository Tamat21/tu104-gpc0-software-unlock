//! Experimental volatile Turing GPC0 awakening probe (Rungs 1/2/3).
//!
//! Opt-in ONLY via marker file `\tx-exp-gpc0-flr.txt` (and optional
//! `\tx-exp-gpc0-swreset.txt` for Rung 3 decoupled SW_RESET).
//!
//! 100% VOLATILE:
//! - NEVER writes FUSE_WDATA (0x0002_100c); asserts it reads 0 before any sense.
//! - NEVER issues FUSE_CTRL CMD_WRITE (0x2); only CMD_SENSE_CTRL (0x3).
//! - Fail-closed: if GPC0 does not enumerate into RING_ENUM_GPC & GR_TOPO,
//!   restores GPC0/PES0/TPC0/THERM_206F0 before OS handoff so Windows never hangs.

#![cfg(feature = "tx")]
#![allow(dead_code)]

use core::time::Duration;
use log::info;
use uefi::boot;

use crate::tx::{TxAssets, TxError, TxGpu};
use crate::tx_booter::{self as tb, BootDesc, BooterHdr};
use crate::tx_fwsec::LayoutOut;

const PMC_BOOT_0: u32 = 0x0000_0000;
const PMC_ENABLE: u32 = 0x0000_0200;
const PMC_ENABLE_PGRAPH: u32 = 1 << 12;

const THERM_206E4: u32 = 0x0002_06e4; // VBIOS DevInit 0x30e18 BA weight table (0xf80=5GPC vs 0xe18=6GPC)
const THERM_206F0: u32 = 0x0002_06f0; // VBIOS DevInit 0x305b2: (~STATUS_OPT_GPC & 0x3f)
const FUSE_CTRL: u32 = 0x0002_1000;
const FUSE_WDATA: u32 = 0x0002_100c;
const FUSE_EN_SW_OVERRIDE: u32 = 0x0002_1040;
const FUSE_DEBUGCTRL: u32 = 0x0002_1060;
const PLM_FLOORSWEEP: u32 = 0x0002_10dc;
const PLM_DEBUGCTRL: u32 = 0x0002_10e0;
const FUSE_21200_NVDEC_GATE: u32 = 0x0002_1200; // TU104/TU106 multi-NVDEC gate (nvlddmkm 0x140886310)

const OPT_GPC_DISABLE: u32 = 0x0002_1350;
const OPT_PRIV_SEC_EN: u32 = 0x0002_1434;
const OPT_PES_GPC0_DIS: u32 = 0x0002_1690;
const OPT_GSP_DEBUG_DIS: u32 = 0x0002_174c;
const OPT_TPC_GPC0_DIS: u32 = 0x0002_1760;
const CTRL_OPT_GPC: u32 = 0x0002_181c;
const CTRL_OPT_TPC_GPC0: u32 = 0x0002_1838;
const CTRL_OPT_PES_GPC0: u32 = 0x0002_19bc;
const STATUS_OPT_GPC: u32 = 0x0002_1c1c;
const STATUS_OPT_TPC_GPC0: u32 = 0x0002_1c38;
const STATUS_OPT_PES_GPC0: u32 = 0x0002_1dbc;
const PTOP_FS_STATUS: u32 = 0x0002_2470;
const PDISP_ID: u32 = 0x0061_0000;

const XVE_RESET: u32 = 0x0008_8700;
const XVE_SW_RESET: u32 = 0x0008_8718;
const PLM_XVE_B: u32 = 0x0008_8ab4;
const XP_PL_CYA_1_0: u32 = 0x0008_c300;
const PLM_XP3G_0: u32 = 0x0008_e1b0;

const RING_COMMAND_DATA: u32 = 0x0012_0048;
const RING_COMMAND: u32 = 0x0012_004c;
const RING_START_RESULTS: u32 = 0x0012_0050;
const RING_INTR0: u32 = 0x0012_0058;
const RING_INTR1: u32 = 0x0012_005c;
const RING_GLOBAL_CTL: u32 = 0x0012_0060;
const RING_DEBUG: u32 = 0x0012_0068;
const RING_ENUM_GPC: u32 = 0x0012_0078;
const PLM_RING_RESET: u32 = 0x0012_00a0;
const PLM_RING_PRIV: u32 = 0x0012_00a4;
const RING_GPC_RS_MAP_BASE: u32 = 0x0012_00c0;
const PPRIV_SYS_DECODE_CFG: u32 = 0x0012_2204;
const PPRIV_GPC5_BASE: u32 = 0x0012_a800;
const PXBAR_GPC5: u32 = 0x0013_cca0;

const GR_TOPO: u32 = 0x0040_9604;
const GR_GPC5_UNIT: u32 = 0x0052_a608;

const SHADOW_START: u32 = 0x0002_1100;
const SHADOW_COUNT: usize = 960;
const FUSE_CTRL_STATE_MASK: u32 = 0x001f_0000;
const FUSE_CTRL_STATE_IDLE: u32 = 0x0004_0000;
const FUSE_CTRL_CMD_MASK: u32 = 0x0000_0003;
const FUSE_CTRL_CMD_SENSE_CTRL: u32 = 0x0000_0003;
const DEBUGCTRL_SENSE_ZERO: u32 = 0x0000_0020;
const VBIOS_START_RING_KEY: u32 = 0x503b_4b49; // RTX 2060 VBIOS @ 0x030dea

#[inline]
fn is_bad(v: u32) -> bool {
    (v & 0xffff_0000) == 0xbadf_0000 || v == u32::MAX
}

#[inline]
fn is_non_overridable(off: u32) -> bool {
    off == 0x0002_1158 || off == 0x0002_12bc
}

fn log_snap(gpu: &TxGpu, tag: &str) {
    let en_sw = gpu.read32_raw(FUSE_EN_SW_OVERRIDE);
    let stat_gpc = gpu.read32_raw(STATUS_OPT_GPC);
    let opt_gpc = gpu.read32_raw(OPT_GPC_DISABLE);
    let stat_pes0 = gpu.read32_raw(STATUS_OPT_PES_GPC0);
    let opt_pes0 = gpu.read32_raw(OPT_PES_GPC0_DIS);
    let ptop_fs = gpu.read32_raw(PTOP_FS_STATUS);
    let t206e4 = gpu.read32_raw(THERM_206E4);
    let t206f0 = gpu.read32_raw(THERM_206F0);
    let enum_gpc = gpu.read32_raw(RING_ENUM_GPC);
    let gr_topo = gpu.read32_raw(GR_TOPO);
    let u5 = gpu.read32_raw(GR_GPC5_UNIT);
    let ppriv5 = gpu.read32_raw(PPRIV_GPC5_BASE);
    let pxbar5 = gpu.read32_raw(PXBAR_GPC5);
    let r_rst_plm = gpu.read32_raw(PLM_RING_RESET);
    let r_priv_plm = gpu.read32_raw(PLM_RING_PRIV);
    let r_dbg = gpu.read32_raw(RING_DEBUG);
    let r_start = gpu.read32_raw(RING_START_RESULTS);
    let r_i0 = gpu.read32_raw(RING_INTR0);
    let r_i1 = gpu.read32_raw(RING_INTR1);
    let enum_fault = (r_i0 >> 3) & 1;
    let mut stpc = [0u32; 6];
    for (i, slot) in stpc.iter_mut().enumerate() {
        *slot = gpu.read32_raw(STATUS_OPT_TPC_GPC0 + (i as u32) * 4);
    }
    let mut gr_units = [0u32; 6];
    for (i, slot) in gr_units.iter_mut().enumerate() {
        *slot = gpu.read32_raw(0x0050_2608 + (i as u32) * 0x8000);
    }
    let pdisp = gpu.read32_raw(PDISP_ID);
    let pmc_en = gpu.read32_raw(PMC_ENABLE);
    info!(
        "EXP-GPC0[{tag}]: EN_SW={en_sw:#x} STAT_GPC={stat_gpc:#x} OPT_GPC={opt_gpc:#x} STAT_PES0={stat_pes0:#x} OPT_PES0={opt_pes0:#x} PTOP_FS={ptop_fs:#x} THERM_206F0={t206f0:#x} THERM_206E4={t206e4:#x}"
    );
    info!(
        "EXP-GPC0[{tag}]: RING_ENUM_GPC={enum_gpc:#x} GR_TOPO={gr_topo:#010x} GR_GPC5_UNIT={u5:#010x} PPRIV_GPC5={ppriv5:#010x} PXBAR_GPC5={pxbar5:#010x} START={r_start:#x} INTR={r_i0:#x}/{r_i1:#x} ENUM_FAULT={enum_fault}"
    );
    info!(
        "EXP-GPC0[{tag}]: RING_PLM={r_priv_plm:#010x} RING_RST_PLM={r_rst_plm:#010x} PDISP={pdisp:#010x} PMC_EN={pmc_en:#010x} RING_DBG={r_dbg:#010x}"
    );
    info!(
        "EXP-GPC0[{tag}]: STAT_TPC0..5=[{:#x},{:#x},{:#x},{:#x},{:#x},{:#x}] GR_UNIT0..5=[{:#x},{:#x},{:#x},{:#x},{:#x},{:#x}]",
        stpc[0], stpc[1], stpc[2], stpc[3], stpc[4], stpc[5],
        gr_units[0], gr_units[1], gr_units[2], gr_units[3], gr_units[4], gr_units[5]
    );
}

fn poll_ring_idle(gpu: &TxGpu) -> bool {
    for _ in 0..300 {
        let v = gpu.read32_raw(RING_COMMAND);
        if !is_bad(v) && (v & 0x3f) == 0 {
            return true;
        }
        boot::stall(Duration::from_micros(100));
    }
    false
}

fn run_vbios_ring_and_pgraph_reset(gpu: &TxGpu) {
    let rst_plm = gpu.read32_raw(PLM_RING_RESET);
    if rst_plm != u32::MAX {
        info!("EXP-GPC0: RING_RESET_PLM={rst_plm:#010x} (closed) - skipping in-place RING_GLOBAL_CTL reset; use doors328 payload to open it");
        return;
    }
    info!("EXP-GPC0: executing exact RM/VBIOS 0x030dcb PRI-ring hard reset + PGRAPH reset...");
    let pmc_orig = gpu.read32_raw(PMC_ENABLE);
    let dec_orig = gpu.read32_raw(PPRIV_SYS_DECODE_CFG);
    gpu.write32(PMC_ENABLE, pmc_orig & !PMC_ENABLE_PGRAPH);
    gpu.write32(PPRIV_SYS_DECODE_CFG, (dec_orig & !0x7) | 0x1);
    gpu.write32(RING_GLOBAL_CTL, 0x1);
    boot::stall(Duration::from_micros(50)); // RM uses 20us (0x4e20 ns)
    gpu.write32(RING_GLOBAL_CTL, 0x0);
    boot::stall(Duration::from_micros(200));
    gpu.write32(RING_COMMAND, 0x3); // ENUMERATE_STATIONS
    let ok1 = poll_ring_idle(gpu);
    gpu.write32(RING_COMMAND_DATA, VBIOS_START_RING_KEY);
    gpu.write32(RING_COMMAND, 0x1); // START_RING
    let ok2 = poll_ring_idle(gpu);
    let mut start_ok = false;
    for _ in 0..300 {
        if (gpu.read32_raw(RING_START_RESULTS) & 1) == 1 {
            start_ok = true;
            break;
        }
        boot::stall(Duration::from_micros(100));
    }
    gpu.write32(RING_COMMAND, 0x2); // ACK_INTERRUPT (clear any stale PRI ring status)
    let ok3 = poll_ring_idle(gpu);
    gpu.write32(PPRIV_SYS_DECODE_CFG, if !is_bad(dec_orig) { dec_orig } else { 0x2 });
    gpu.write32(PMC_ENABLE, pmc_orig | PMC_ENABLE_PGRAPH);
    boot::stall(Duration::from_millis(5));
    info!("EXP-GPC0: RM/VBIOS PRI-ring + PGRAPH reset done (enum_idle={ok1} start_idle={ok2} start_conn={start_ok} ack_idle={ok3})");
}

fn gpc0_is_awake(gpu: &TxGpu, expected_gpcs: u32) -> bool {
    let sg = gpu.read32_raw(STATUS_OPT_GPC);
    let rg = gpu.read32_raw(RING_ENUM_GPC);
    let gt = gpu.read32_raw(GR_TOPO);
    let u5 = gpu.read32_raw(GR_GPC5_UNIT);
    let ppriv5 = gpu.read32_raw(PPRIV_GPC5_BASE);
    let pdisp = gpu.read32_raw(PDISP_ID);
    // In UEFI pre-OS state, PGRAPH is held in reset (PMC_ENABLE=0x40000101), so ALL live
    // GR_UNIT0..5 read 0xbadf1200 (IN_RESET), whereas a floorswept/non-existent GPC reads
    // 0xbadf2025 or 0xbadf1301. Accept either live (!is_bad) or clean IN_RESET (0xbadf1200).
    let u5_present = !is_bad(u5) || u5 == 0xbadf_1200;
    !is_bad(sg)
        && (sg & 1) == 0
        && !is_bad(rg)
        && (rg & 0x1f) == expected_gpcs
        && !is_bad(gt)
        && (gt & 0x1f) == expected_gpcs
        && !is_bad(ppriv5)
        && !is_bad(pdisp)
        && u5_present
}

/// Rung 3 (NVIDIA MODS lrfuseaccessor.cpp:239-243): Decoupled Hot Reset (SBR).
/// Clears NV_XVE_RESET_CTRL (0x88700) bit 17 (ASSERT_FUNDAMENTAL_RESET_ON_HOT_RESET = 0)
/// so PCIe Secondary Bus Reset resets the full chip/PRI-ring/XBAR/PGRAPH/DevInit
/// WITHOUT asserting fundamental reset to the FUSE macro!
fn try_decoupled_sbr(gpu: &TxGpu) -> bool {
    let xve_plm = gpu.read32_raw(PLM_XVE_B);
    let xve_rst_pre = gpu.read32_raw(XVE_RESET);
    info!("EXP-GPC0[SBR-PRE]: XVE_B_PLM={xve_plm:#010x} XVE_RESET_CTRL(0x88700)={xve_rst_pre:#010x}");
    if is_bad(xve_rst_pre) {
        info!("EXP-GPC0[SBR]: REFUSED - XVE_RESET_CTRL unreadable");
        return false;
    }
    if (xve_rst_pre & 0x0002_0000) != 0 {
        gpu.write32(XVE_RESET, xve_rst_pre & !0x0002_0000);
        let rb = gpu.read32_raw(XVE_RESET);
        info!("EXP-GPC0[SBR]: XVE_RESET_CTRL bit17 clear: {xve_rst_pre:#010x} -> {rb:#010x}");
        if (rb & 0x0002_0000) != 0 {
            info!("EXP-GPC0[SBR]: REFUSED - bit 17 stayed 1 (SBR would promote to Fundamental Reset and wipe fuse shadows!)");
            return false;
        }
    }
    let mut baseline = [0u32; 16];
    for (i, slot) in baseline.iter_mut().enumerate() {
        *slot = gpu.pci.config_read_u32((i as u32) * 4);
    }
    let outcome = crate::revive::sbr_gpu_in_transaction(gpu, &baseline);
    info!("EXP-GPC0[SBR]: sbr_gpu_in_transaction outcome={outcome:?}");
    if outcome != crate::revive::SbrOutcome::Verified {
        return false;
    }
    let _ = gpu.poll_us(crate::tx::regs::GFW_BOOT, 0xff, 0xff, 5_000_000, false);
    let _ = gpu.poll_us(crate::tx::regs::GFW_CPUCTL, 0x10, 0x10, 10_000_000, false);
    info!("EXP-GPC0[SBR]: post-SBR GFW wait completed");
    true
}

/// Optional Rung 4: decoupled NV_XVE_RESET (bit 17 = 0) + NV_XVE_SW_RESET (PCI cfg 0x718).
/// Mirrors NVIDIA kernel_bif_gp10X.c:132-186. Only runs if Extended PCIe config space
/// at 0x718 matches BAR0 0x88718 (fail-closed if firmware PciIo cannot access ECAM).
fn try_decoupled_sw_reset(gpu: &TxGpu) -> bool {
    let xve_plm = gpu.read32_raw(PLM_XVE_B);
    let xp_plm = gpu.read32_raw(PLM_XP3G_0);
    let xve_rst_pre = gpu.read32_raw(XVE_RESET);
    let bar_sw = gpu.read32_raw(XVE_SW_RESET);
    let cfg_sw = gpu.pci.config_read_u32(0x718);
    info!(
        "EXP-GPC0[SWRESET-PRE]: XVE_B_PLM={xve_plm:#010x} XP3G_PLM0={xp_plm:#010x} XVE_RESET={xve_rst_pre:#010x} BAR_SW={bar_sw:#010x} CFG_718={cfg_sw:#010x}"
    );
    if is_bad(bar_sw) || cfg_sw != bar_sw {
        info!("EXP-GPC0[SWRESET]: REFUSED - PciIo cfg 0x718 != BAR0 0x88718 (no ECAM reach)");
        return false;
    }

    // 1. Decouple hot/sw reset from fundamental fuse reset (clear XVE_RESET bit 17)
    if xve_plm == u32::MAX && (xve_rst_pre & 0x0002_0000) != 0 {
        gpu.write32(XVE_RESET, xve_rst_pre & !0x0002_0000);
        let rb = gpu.read32_raw(XVE_RESET);
        info!("EXP-GPC0[SWRESET]: XVE_RESET bit17 clear rb={rb:#010x}");
    }

    // 2. Set NV_XP_PL_CYA_1(0) BLOCK_HOST2XP_HOLD_LTSSM (bit 4) to prevent LTSSM drop
    let cya_pre = gpu.read32_raw(XP_PL_CYA_1_0);
    if !is_bad(cya_pre) {
        gpu.write32(XP_PL_CYA_1_0, cya_pre | 0x10);
        let cya_rb = gpu.read32_raw(XP_PL_CYA_1_0);
        info!("EXP-GPC0[SWRESET]: XP_PL_CYA_1={cya_pre:#010x} -> {cya_rb:#010x}");
        if (cya_rb & 0x10) == 0 {
            info!("EXP-GPC0[SWRESET]: REFUSED - BLOCK_HOST2XP_HOLD_LTSSM did not stick");
            return false;
        }
    } else {
        info!("EXP-GPC0[SWRESET]: REFUSED - XP_PL_CYA_1 unreadable ({cya_pre:#010x})");
        return false;
    }

    // 3. Save PCI config 0x04..0x24 and clear BME
    let mut saved = [0u32; 10];
    for (i, slot) in saved.iter_mut().enumerate() {
        *slot = gpu.pci.config_read_u32(0x04 + (i as u32) * 4);
    }
    gpu.pci.cfg_write_u16(0x04, (saved[0] as u16) & !0x0004);

    // 4. Assert NV_XVE_SW_RESET_RESET (bit 0 = 1), wait 4 ms, then deassert via PCI cfg 0x718
    gpu.pci.cfg_write_u32(0x718, cfg_sw | 0x1);
    boot::stall(Duration::from_millis(4));
    let cur = gpu.pci.config_read_u32(0x718);
    // Keep defined fields per kernel_bif_gp10X.c:176-183 (clear undefined bit 3 & 31:28, clear RESET bit 0)
    let deassert = (cur & 0x0fff_fff6) & !0x1;
    gpu.pci.cfg_write_u32(0x718, deassert);
    boot::stall(Duration::from_millis(100));

    // 5. Restore PCI BARs & command (without BME; Pass 2 will re-arm BME)
    gpu.pci.cfg_write_u16(0x04, 0x0000);
    for i in (2..10).rev() {
        gpu.pci.cfg_write_u32(0x04 + (i as u32) * 4, saved[i]);
    }
    gpu.pci.cfg_write_u16(0x04, (saved[0] as u16) & !0x0004);

    // 6. Wait for GFW/DevInit completion
    let _ = gpu.poll_us(crate::tx::regs::GFW_BOOT, 0xff, 0xff, 5_000_000, false);
    let _ = gpu.poll_us(crate::tx::regs::GFW_CPUCTL, 0x10, 0x10, 10_000_000, false);
    info!("EXP-GPC0[SWRESET]: reset cycle completed");
    true
}

/// Pass 2: after FLR or SW_RESET, re-arm BME, re-ignite FWSEC if WPR2 dropped,
/// and re-fire the Turing booter so FEAT_PLM / SS0 / SS1 (and fuse PLMs for rollback)
/// are live again. Mirrors STAGING-FALLBACK (tx.rs:1600-1675).
fn pass2_reignite_booter(
    gpu: &TxGpu,
    assets: &TxAssets,
    layout: &LayoutOut,
    hdr: &BooterHdr,
    booter_view: &[u8],
    boot_desc: &BootDesc,
    sig_size: usize,
    stock_dev: u64,
) -> bool {
    let cmd_pre = gpu.pci.config_read_u16(0x04);
    gpu.pci.cfg_write_u16(0x04, cmd_pre | 0x0004);
    let cmd_rb = gpu.pci.config_read_u16(0x04);
    info!("EXP-GPC0[PASS2]: GPU BME re-armed (cmd={cmd_pre:#06x} -> {cmd_rb:#06x})");

    let wpr_hi = gpu.read32_raw(crate::tx::regs::WPR2_HI);
    if (wpr_hi >> 4) == 0 {
        let Some(bl) = assets.bl.as_ref() else {
            info!("EXP-GPC0[PASS2]: \\sec2_bl_tu10x.bin missing - cannot re-ignite FWSEC");
            return false;
        };
        if let Err(e) = crate::tx_fwsec::fwsec_ignite_tu10x(gpu, layout, bl, false) {
            info!("EXP-GPC0[PASS2]: FWSEC re-ignition failed ({e:?})");
            return false;
        }
        info!("EXP-GPC0[PASS2]: FWSEC re-ignited, WPR2 up");
    } else {
        info!("EXP-GPC0[PASS2]: WPR2 already up (hi={wpr_hi:#x}) - skipping FWSEC");
    }

    let sig2 = gpu.pci.dma_alloc(sig_size.max(4096));
    let meta2 = gpu.pci.dma_alloc(tb::WPR_META_SIZE);
    let boot2 = gpu.pci.dma_alloc(assets.gsp_boot.len());
    let radix2 = tb::radix_build(gpu, &assets.gsp_image);

    let (Ok(mut sig2), Ok(mut meta2), Ok(mut boot2), Ok(mut radix2)) =
        (sig2, meta2, boot2, radix2)
    else {
        info!("EXP-GPC0[PASS2]: DMA alloc failed");
        return false;
    };

    unsafe {
        match &assets.v67 {
            Some(v67) => core::ptr::copy_nonoverlapping(v67.as_ptr(), sig2.host, tb::V67_SIZE),
            None => core::ptr::copy_nonoverlapping(
                assets.stock_sig.as_ptr(),
                sig2.host,
                assets.stock_sig.len(),
            ),
        }
        core::ptr::copy_nonoverlapping(
            assets.gsp_boot.as_ptr(),
            boot2.host,
            assets.gsp_boot.len(),
        );
    }

    let packed = unsafe {
        let m = core::slice::from_raw_parts_mut(meta2.host, tb::WPR_META_SIZE);
        tb::wpr_meta_pack(
            m,
            layout,
            assets.family,
            1 << 20,
            sig2.dev,
            sig_size as u64,
            radix2.level0,
            assets.gsp_image.len() as u64,
            boot2.dev,
            boot_desc,
        )
        .is_ok()
    };

    let mut ok = false;
    if packed {
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
        if tb::booter_fire_direct(gpu, hdr, booter_view, meta2.dev).is_ok() {
            let mv2 = unsafe { core::slice::from_raw_parts(meta2.host, tb::WPR_META_SIZE) };
            ok = tb::verify_execution_tu10x(gpu, true, mv2).is_ok();
        }
        unsafe {
            let m = core::slice::from_raw_parts_mut(meta2.host, tb::WPR_META_SIZE);
            tb::signature_restore(m, stock_dev, assets.stock_sig.len() as u64);
        }
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
    }

    let _ = sig2.release(gpu.pci);
    let _ = meta2.release(gpu.pci);
    let _ = boot2.release(gpu.pci);
    let _ = radix2.dma.release(gpu.pci);

    if ok {
        let _ = tb::write_selector(gpu, "SS0", tb::TU10X_FEAT_SS0, tb::SS0_UNLOCK);
        let _ = tb::write_selector(gpu, "SS1", tb::TU10X_FEAT_SS1, tb::SS1_UNLOCK);
        info!("EXP-GPC0[PASS2]: Booter verified & SS0/SS1 restored");
    } else {
        info!("EXP-GPC0[PASS2]: Booter verification failed");
    }
    ok
}

/// Entry point called from `tx.rs` on Turing when `\tx-exp-gpc0-flr.txt` exists.
pub fn run_tu10x_gpc0_flr_experiment(
    gpu: &TxGpu,
    assets: &TxAssets,
    layout: &LayoutOut,
    hdr: &BooterHdr,
    booter_view: &[u8],
    boot_desc: &BootDesc,
    sig_size: usize,
    meta_host: *mut u8,
    stock_dev: u64,
) -> Result<(), TxError> {
    info!("EXP-GPC0: ========================================================");
    info!("EXP-GPC0: BEGIN volatile Turing GPC0 awakening experiment (Rung 1->2->3)");
    info!("EXP-GPC0: STRICT INVARIANTS: FUSE_WDATA never written, CMD_WRITE never issued");

    let boot0 = gpu.read32_raw(PMC_BOOT_0);
    let die_id = (boot0 >> 20) & 0xfff;
    let (gpcs, width_mask): (usize, u32) = match die_id {
        0x162 => (6, 0x3f), // TU102
        0x164 => (6, 0x0f), // TU104 (RTX 2060 TU104-150!)
        0x166 => (3, 0x3f), // TU106
        _ => {
            info!("EXP-GPC0: REFUSED - unsupported die_id={die_id:#x} (boot0={boot0:#010x})");
            return Err(TxError::ETpcEdit);
        }
    };
    let expected_gpcs = gpcs as u32;

    log_snap(gpu, "PRE");

    // Preflight checks
    let plm_dbg = gpu.read32_raw(PLM_DEBUGCTRL);
    let plm_fs = gpu.read32_raw(PLM_FLOORSWEEP);
    let wdata = gpu.read32_raw(FUSE_WDATA);
    let fuse_ctrl = gpu.read32_raw(FUSE_CTRL);
    let stat_gpc_pre = gpu.read32_raw(STATUS_OPT_GPC);
    if plm_dbg != u32::MAX || plm_fs != u32::MAX || wdata != 0 {
        info!("EXP-GPC0: REFUSED preflight (dbg_plm={plm_dbg:#x} fs_plm={plm_fs:#x} wdata={wdata:#x})");
        return Err(TxError::ETpcEdit);
    }
    if (fuse_ctrl & FUSE_CTRL_STATE_MASK) != FUSE_CTRL_STATE_IDLE
        || (fuse_ctrl & FUSE_CTRL_CMD_MASK) != 0
    {
        info!("EXP-GPC0: REFUSED - FUSE_CTRL not idle ({fuse_ctrl:#010x})");
        return Err(TxError::ETpcEdit);
    }
    if is_bad(stat_gpc_pre) || (stat_gpc_pre & 1) == 0 {
        info!("EXP-GPC0: REFUSED - GPC0 is not disabled (STAT_GPC={stat_gpc_pre:#x})");
        return Err(TxError::ETpcEdit);
    }

    // Save exact pre-edit targets
    let pre_opt_gpc = gpu.read32_raw(OPT_GPC_DISABLE);
    let pre_ctrl_gpc = gpu.read32_raw(CTRL_OPT_GPC);
    let pre_opt_pes0 = gpu.read32_raw(OPT_PES_GPC0_DIS);
    let pre_ctrl_pes0 = gpu.read32_raw(CTRL_OPT_PES_GPC0);
    let pre_t206f0 = gpu.read32_raw(THERM_206F0);
    let mut pre_opt_tpc = [0u32; 6];
    let mut pre_ctrl_tpc = [0u32; 6];
    let mut def_tpc = [0u32; 6];
    for g in 0..gpcs {
        let off = (g as u32) * 4;
        pre_opt_tpc[g] = gpu.read32_raw(OPT_TPC_GPC0_DIS + off);
        pre_ctrl_tpc[g] = gpu.read32_raw(CTRL_OPT_TPC_GPC0 + off);
        let def_reg = crate::cmp_fuse_core::TPC_EDIT_DEFECTIVE[g];
        let cp_reg = crate::cmp_fuse_core::TPC_EDIT_DISABLE_CP[g];
        let def_v = if def_reg != 0 { gpu.read32_raw(def_reg) } else { 0 };
        let cp_v = if cp_reg != 0 { gpu.read32_raw(cp_reg) } else { 0 };
        def_tpc[g] = (def_v | cp_v) & width_mask;
    }
    let unlock_def_all = crate::tx::probe_file("\\tx-exp-def-all.txt");
    let unlock_def_gpc4 = unlock_def_all || crate::tx::probe_file("\\tx-exp-def-gpc4.txt");
    let unlock_def_gpc5 = unlock_def_all || crate::tx::probe_file("\\tx-exp-def-gpc5.txt");
    if unlock_def_gpc4 || unlock_def_gpc5 {
        info!(
            "EXP-GPC0: OPT-IN DEF PROBE ARMED (def_gpc4={unlock_def_gpc4}, def_gpc5={unlock_def_gpc5}) - 100% volatile diagnostic"
        );
        if unlock_def_gpc4 && gpcs > 4 {
            def_tpc[4] = 0;
        }
        if unlock_def_gpc5 && gpcs > 5 {
            def_tpc[5] = 0;
        }
    }
    info!(
        "EXP-GPC0: effective TPC keep-masks GPC0..5=[{:#x},{:#x},{:#x},{:#x},{:#x},{:#x}]",
        def_tpc[0], def_tpc[1], def_tpc[2], def_tpc[3], def_tpc[4], def_tpc[5]
    );

    // Snapshot all 960 fuse shadows before Row-0/1 re-sense
    let mut shadows = [0u32; SHADOW_COUNT];
    for (i, slot) in shadows.iter_mut().enumerate() {
        *slot = gpu.read32_raw(SHADOW_START + (i as u32) * 4);
    }

    // Row-0/1 re-sense (volatile shadow unlock)
    let orig_dbg = gpu.read32_raw(FUSE_DEBUGCTRL);
    gpu.write32(FUSE_DEBUGCTRL, orig_dbg | DEBUGCTRL_SENSE_ZERO);
    gpu.write32(FUSE_CTRL, FUSE_CTRL_CMD_SENSE_CTRL);
    let mut sense_ok = false;
    for _ in 0..500 {
        let fc = gpu.read32_raw(FUSE_CTRL);
        if (fc & FUSE_CTRL_STATE_MASK) == FUSE_CTRL_STATE_IDLE && (fc & FUSE_CTRL_CMD_MASK) == 0 {
            sense_ok = true;
            break;
        }
        boot::stall(Duration::from_micros(100));
    }
    gpu.write32(FUSE_DEBUGCTRL, orig_dbg);
    if !sense_ok {
        info!("EXP-GPC0: sense timeout");
        return Err(TxError::ETpcEdit);
    }

    gpu.write32(FUSE_EN_SW_OVERRIDE, 1);
    if gpu.read32_raw(FUSE_EN_SW_OVERRIDE) != 1 {
        info!("EXP-GPC0: EN_SW_OVERRIDE=1 did not latch");
        return Err(TxError::ETpcEdit);
    }

    // Restore non-target shadows
    let mut restored = 0u32;
    for (i, &pre_v) in shadows.iter().enumerate() {
        let off = SHADOW_START + (i as u32) * 4;
        if is_non_overridable(off) || is_bad(pre_v) {
            continue;
        }
        if gpu.read32_raw(off) != pre_v {
            gpu.write32(off, pre_v);
            restored += 1;
        }
    }
    if gpu.read32_raw(OPT_PRIV_SEC_EN) != 1 || gpu.read32_raw(OPT_GSP_DEBUG_DIS) != 1 {
        info!("EXP-GPC0: security fuse restore mismatch - aborting");
        return Err(TxError::ETpcEdit);
    }
    info!("EXP-GPC0: Row-0/1 sense OK (restored {restored} shadows, EN_SW_OVERRIDE=1)");

    // Write 3-plane GPC0 unlock + safe [OFF] TPCs across GPC0..5 (NEVER touch DEF|CP!)
    // Note: skip THERM_206F0 write (PLM-protected at PL0, caused RING_INTR0=0x100 in run1).
    gpu.write32(OPT_GPC_DISABLE, pre_opt_gpc & !0x1);
    gpu.write32(CTRL_OPT_GPC, pre_ctrl_gpc & !0x1);
    gpu.write32(OPT_PES_GPC0_DIS, pre_opt_pes0 & !0x3);
    gpu.write32(CTRL_OPT_PES_GPC0, pre_ctrl_pes0 & !0x3);
    for g in 0..gpcs {
        let off = (g as u32) * 4;
        // Keep ONLY real DEF|CP disabled; clear all healthy [OFF] bits
        let safe_keep = def_tpc[g];
        let new_opt = (pre_opt_tpc[g] & !width_mask) | safe_keep;
        let new_ctrl = (pre_ctrl_tpc[g] & !width_mask) | safe_keep;
        gpu.write32(OPT_TPC_GPC0_DIS + off, new_opt);
        gpu.write32(CTRL_OPT_TPC_GPC0 + off, new_ctrl);
    }
    let _ = pre_t206f0;
    for _ in 0..50 {
        if (gpu.read32_raw(STATUS_OPT_GPC) & 1) == 0 {
            break;
        }
        boot::stall(Duration::from_micros(100));
    }
    // Log ONLY FUSE-domain registers before reset: reading GR_UNIT0..5 while
    // STAT_GPC=0 disagrees with RING_ENUM_GPC=5 stalls the PRI ring (0xbad00100).
    {
        let sg = gpu.read32_raw(STATUS_OPT_GPC);
        let sp = gpu.read32_raw(STATUS_OPT_PES_GPC0);
        let ptop = gpu.read32_raw(PTOP_FS_STATUS);
        let mut st = [0u32; 6];
        for (i, slot) in st.iter_mut().enumerate() {
            *slot = gpu.read32_raw(STATUS_OPT_TPC_GPC0 + (i as u32) * 4);
        }
        info!(
            "EXP-GPC0[AFTER-FUSE]: STAT_GPC={sg:#x} STAT_PES0={sp:#x} PTOP_FS={ptop:#x} STAT_TPC0..5=[{:#x},{:#x},{:#x},{:#x},{:#x},{:#x}]",
            st[0], st[1], st[2], st[3], st[4], st[5]
        );
    }

    // Restore stock signature before PCIe FLR / reset.
    // Proven live on TU104-150 (sbr_run2_loader.log): PCIe FLR preserves EN_SW=1 + all
    // fuse shadow overrides AND cleanly re-runs VBIOS GFW/DevInit in full 6-GPC mode
    // (THERM_206F0=0x3f, THERM_206E4=0xe48, RING_ENUM_GPC=6, GR_TOPO=6, PDISP live, INTR=0)!
    unsafe {
        let m = core::slice::from_raw_parts_mut(meta_host, tb::WPR_META_SIZE);
        tb::signature_restore(m, stock_dev, assets.stock_sig.len() as u64);
    }
    core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);

    // Optional marker \tx-exp-gpc0-ringonly.txt runs Rung 1 without FLR; default is Two-Pass
    // PCIe FLR (proven clean), or Rung 3 Decoupled SBR if \tx-exp-gpc0-sbr.txt is present.
    let want_ringonly = crate::tx::probe_file("\\tx-exp-gpc0-ringonly.txt");
    let want_sbr = crate::tx::probe_file("\\tx-exp-gpc0-sbr.txt");
    let want_swreset = crate::tx::probe_file("\\tx-exp-gpc0-swreset.txt");
    if want_ringonly {
        run_vbios_ring_and_pgraph_reset(gpu);
        log_snap(gpu, "POST-RING-RESET");
        if gpc0_is_awake(gpu, expected_gpcs) {
            info!("EXP-GPC0: *** JACKPOT AT RUNG 1 (NO FLR NEEDED) - 6 GPCs LIVE!! ***");
            return Ok(());
        }
    }
    if want_sbr {
        info!("EXP-GPC0: \\tx-exp-gpc0-sbr.txt present - running Rung 3 Decoupled SBR (0x88700 bit17=0 + Hot Reset, NVIDIA MODS method)...");
        let ran = try_decoupled_sbr(gpu);
        log_snap(gpu, "POST-DECOUPLED-SBR");
        if !ran {
            info!("EXP-GPC0: Decoupled SBR refused/skipped -> falling back to Rung 2 PCIe FLR...");
            if let Err(e) = tb::flr_phase(gpu, assets.family, false) {
                info!("EXP-GPC0: PCIe FLR failed ({e:?})");
                return Err(TxError::ETpcEdit);
            }
            log_snap(gpu, "POST-FLR");
        }
    } else if want_swreset {
        info!("EXP-GPC0: \\tx-exp-gpc0-swreset.txt present - running Rung 4 decoupled SW_RESET...");
        let ran = try_decoupled_sw_reset(gpu);
        log_snap(gpu, "POST-SWRESET");
        if !ran {
            info!("EXP-GPC0: falling back to Rung 2 PCIe FLR...");
            let _ = tb::flr_phase(gpu, assets.family, false);
            log_snap(gpu, "POST-FLR");
        }
    } else {
        info!("EXP-GPC0: issuing Two-Pass PCIe FLR (preserves fuse shadows + re-runs VBIOS GFW/DevInit in 6-GPC mode)...");
        if let Err(e) = tb::flr_phase(gpu, assets.family, false) {
            info!("EXP-GPC0: PCIe FLR failed ({e:?})");
            return Err(TxError::ETpcEdit);
        }
        log_snap(gpu, "POST-FLR");
    }

    // Pass 2: re-ignite FWSEC + Booter to re-open FEAT_PLM/SS0/SS1 (and FUSE PLMs for rollback if needed)
    let pass2_ok = pass2_reignite_booter(
        gpu,
        assets,
        layout,
        hdr,
        booter_view,
        boot_desc,
        sig_size,
        stock_dev,
    );
    log_snap(gpu, "POST-PASS2");

    if gpc0_is_awake(gpu, expected_gpcs) {
        info!("EXP-GPC0: *** JACKPOT POST-FLR!! 6 GPCs LIVE (RING_ENUM_GPC=6, GR_TOPO=6, PPRIV_GPC5=0, PDISP=ok, 44 SM + 2x Tensor)!! ***");
        return Ok(());
    }

    // Fail-closed rollback: restore GPC0 disable bits WITHOUT reading GR_UNIT across a mismatch,
    // then issue a clean FLR so RING_ENUM_GPC returns cleanly to 5 before OS handoff.
    let stat_now = gpu.read32_raw(STATUS_OPT_GPC);
    if !is_bad(stat_now) && (stat_now & 1) == 0 {
        info!("EXP-GPC0: VERDICT = SURVIVED-RESET-BUT-NOT-AWAKE -> clean fail-closed rollback + FLR");
        if pass2_ok && gpu.read32_raw(PLM_FLOORSWEEP) == u32::MAX {
            gpu.write32(OPT_GPC_DISABLE, pre_opt_gpc);
            gpu.write32(CTRL_OPT_GPC, pre_ctrl_gpc);
            gpu.write32(OPT_PES_GPC0_DIS, pre_opt_pes0);
            gpu.write32(CTRL_OPT_PES_GPC0, pre_ctrl_pes0);
            gpu.write32(OPT_TPC_GPC0_DIS, pre_opt_tpc[0]);
            gpu.write32(CTRL_OPT_TPC_GPC0, pre_ctrl_tpc[0]);
            boot::stall(Duration::from_millis(2));
            let _ = tb::flr_phase(gpu, assets.family, false);
            log_snap(gpu, "FAIL-CLOSED-ROLLBACK-POST-FLR");
            return Ok(());
        } else {
            info!("EXP-GPC0: Pass2 PLMs unavailable for rollback -> triggering clean FLR/abort");
            return Err(TxError::ETpcEdit);
        }
    } else {
        info!("EXP-GPC0: VERDICT = RESET-WIPED-FUSE-SHADOWS (STAT_GPC={stat_now:#x} back to factory stock -> clean Windows handoff)");
        return Ok(());
    }
}
