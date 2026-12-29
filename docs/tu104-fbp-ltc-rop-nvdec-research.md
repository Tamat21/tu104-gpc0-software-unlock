**English** | [Русский](tu104-fbp-ltc-rop-nvdec-research.ru.md) · [← Back to README](../README.md)

# Turing `TU104` Memory Subsystem (`FBP` / `FBPA` / `ROP_L2` / `HALF_FBPA`) & Engine Research

Deep hardware/firmware research note on **NVIDIA Turing `TU104`** (`RTX 2060 6 GB TU104-150-A1`, `10DE:1E89`, compared register-by-register against an uncut `RTX 2080 SUPER TU104-450`).

Covers:
1. Verified Turing `TU104` `0x21xxx` fuse map for `FBP`, `FBPA`, `FBIO`, `ROP_L2`, `HALF_FBPA`, `HALF_LTC`, and `NVDEC`.
2. Proof of **why DRAM-less software-only L2/ROP unlocking cannot work** on Turing (even with Two-Pass PCIe FLR).
3. **Pre-solder silicon diagnostic guide & BGA mod blueprint** (including `256-bit / 8 GB` full-FBP and `224-bit / 7 GB` `HALF_FBPA` single-LTC salvage paths for hardware modders).
4. Complete audit of all remaining fixed-function blocks on `TU104-150` (`L2 slices`, `ROPs`, `NVENC`, `CE`, `NVDEC1`, `NVLINK`).

> [!WARNING]
> **Fact vs Theory Boundary:** All register offsets, live fuse values, VBIOS/driver behaviors, and hardware blockers below are **verified primary facts** (from live `TU104-150-A1` MMIO dumps, VBIOS DevInit disassembly, `gsp_tu10x` / `nvlddmkm`, `NVIDIA/open-gpu-doc`, `NVIDIA/open-gpu-kernel-modules`, `OE4T/linux-nvgpu`, Linux Nouveau, and patent `US20150149713A1`). The BGA GDDR6 soldering + `HALF_FBPA` / full-FBP unlock sequences in Section 3 are **theoretical engineering blueprints** — **not** physically soldered or tested on hardware.

---

## 1. Verified Turing `TU104` Fuse & Topology Map

Full `TU104` silicon (`NV_PTOP_SCAL_*`):
- `NV_PTOP_SCAL_NUM_FBPS (0x22438) = 4` (`FBP0..3`)
- `NV_PTOP_SCAL_NUM_FBPAS (0x2243c) = 4`, `NV_PTOP_SCAL_NUM_FBPA_PER_FBP (0x22458) = 1` (each 64-bit `FBPA` drives `2 × 32-bit` GDDR6 channels)
- `NV_PTOP_SCAL_NUM_LTC_PER_FBP (0x22450) = 2` (`8` LTCs max: `LTC0..7`)
- `NV_PTOP_SCAL_NUM_SLICES_PER_LTC (0x2245c) = 4` (`4 × 128 KB = 512 KB L2` + `8 ROPs` per LTC → `1 MB L2` + `16 ROPs` per FBP)
- Unlike Ampere (`GA10x`) and Ada (`AD10x`), **Turing ROPs sit inside the FBP backend (`BES`, `0x410000`)**, coupled 1:1 to active LTCs — not inside GPCs.

### Exact Turing `TU104` `0x21xxx` Fuse Planes

| Unit / Plane | `OPT_*` (Fuse / Shadow) | `OPT_*_CP` | `OPT_*_DEFECTIVE` | `CTRL_OPT_*` | `STATUS_OPT_*` | Live Sample (`TU104-150-A1`) |
| :--- | :---: | :---: | :---: | :---: | :---: | :--- |
| **FBP** | `0x021364` | `0x021234` | `0x0215cc` | `0x021938` | `0x021d38` | `OPT=0x8`, `DEF=0x0`, `STAT=0xf8` (`FBP3` off; bits 7:4 hardwired 1) |
| **FBPA** | `0x021368` | `0x021464` | `0x0215d0` | — | `0x021c18` | `OPT=0x8`, `DEF=0x0`, `STAT=0x8` (`FBPA3` off) |
| **FBIO** | `0x02136c` | `0x021460` | `0x0215d4` | `0x021814` | `0x021c14` | `OPT=0x8`, `DEF=0x0`, `STAT=0x8` (`FBIO3` off) |
| **ROP_L2** | `0x0212c4` | `0x0212e4` | `0x0215e8` | `0x021970+4f` | `0x021d70+4f` | `OPT=0xc0` (`LTC6,7` off), **`DEF=0x40` (`LTC6` defective!)**, **`CP=0x40`**, `STAT_FBP0..3=[0,0,0,3]` |
| **HALF_FBPA** | `0x02149c` (`_ENABLE`) | — | — | `0x021800` | `0x021c00` | `STAT=0x0` (all active FBPs full 64-bit) |
| **HALF_LTC** | `0x02160c` (`_ENABLE`) | — | — | `0x021810` | `0x021c10` | `STAT=0x0` (reflected in `0x100ec0` bit 7) |
| **L2 Slices** | *(absent on Turing)* | — | — | — | — | `0x14002c + 0x2000*k = 0x44` on `LTC0..5` (`4/4` slices = `3,072 KB` total; 0 cut) |
| **NVDEC** | `0x021378` | `0x021458` | `0x0215e0` | — | `0x021c24` | `OPT=0x6`, `DEF=0x0`, `CP=0x0`, `STAT=0x6` (`NVDEC1` clean; RM gate `0x21200=0`) |

> **Key finding on our sample die:** Even though `OPT_FBP_DEFECTIVE = 0`, `OPT_FBPA_DEFECTIVE = 0`, and `OPT_FBIO_DEFECTIVE = 0`, reading `OPT_ROP_L2_DEFECTIVE (0x215e8)` revealed **`0x40` (bit 6 = `LTC6`) is factory wafer-probe defective**, while **`LTC7` (bit 7 = `+512 KB L2` / `+8 ROPs`) is clean silicon (`DEF=0`, `CP=0`)**.

---

## 2. Why Software-Only DRAM-less L2 / ROP Unlocking Cannot Work on Turing

Even though **Two-Pass PCIe FLR** can refresh whole-partition topology latches across VBIOS DevInit (as proven for `GPC0`), enabling an unpopulated FBP's `LTC`/`ROP` in software **without physical GDDR6 soldered to that FBP** hits four hard silicon barriers:

1. **No Inter-FBP `LTC → FBPA` Crossbar Wires (`US20150149713A1` & Nouveau `ramgm200.c`):**
   - Datapath: `GPCs / HUB / HSHUB / FBHUB <-> XBAR <-> LTC (L2 + ROP) <-> local FBPA <-> GDDR6`.
   - The famous Maxwell `GM204` (GTX 970 `3.5 + 0.5 GB`) crossbar mux operates **strictly intra-FBP** (between the 2 LTCs and 2×32-bit DRAM subpartitions *inside the same 64-bit FBP*), and in the opposite direction (1 active LTC sharing 2 populated DRAM channels). There is **no physical crossbar routing misses from `FBP3`'s `LTC7` to `FBPA0..2`**.
2. **Global Single-Count Address & ROP Interleaving (`NUM_ACTIVE_LTCS`):**
   - `gsp_tu10x`, `nvlddmkm`, `OE4T/linux-nvgpu`, and Linux Nouveau (`gr/tu102.c`) read `RING_ENUM_LTC (0x12006c)` and program the **same** active LTC count across six coupled blocks:
     - `NV_PFB_FBHUB_NUM_ACTIVE_LTCS (0x100800)[4:0]`
     - `NV_PFB_PRI_MMU_NUM_ACTIVE_LTCS (0x100ec0)[4:0]`
     - `NV_PFB_HSHUB_NUM_ACTIVE_LTCS (0x1fbc20)`
     - `NV_PLTCG_LTCS_MISC_LTC_NUM_ACTIVE_LTCS (0x17e000)` & `CBC (0x17e27c)`
     - `NV_PFB_FBPA + 0x164 / 0x16c`
     - `NV_PGRAPH_PRI_BES_ZROP_SETTINGS (0x408850)` & `CROP_SETTINGS (0x408958)`
   - All Vidmem physical addresses (including ReBAR BAR1 mappings), screen-space ROP tiles, and compression tag (`CBC`) backing stores stripe uniformly modulo `NUM_ACTIVE_LTCS`. There is **no hardware mode** to exclude a specific LTC from Vidmem/ROP/CBC hashing so it acts as a "Sysmem-only" or "victim-only" L2 cache.
   - As soon as any allocation, ROP tile (>512 KB — smaller than a single 1080p render target), or `CBC_CLEAR (0x17e26c)` flushes through the DRAM-less LTC, the request hits a floorswept/unbacked `FBPA` → bus hang / `CBC` timeout / fatal `Xid 79`.
3. **`HALF_FBPA (0x2149c)` and Mixed-Memory (`LOCAL_MEMORY_RANGE 0x100ce0`) Still Require ≥1 Populated DRAM Chip:**
   - Verified in VBIOS (`rtx2060` DevInit `0x2cd8e..0x2cdd6`, `0x2f37c..0x2f3dc`) and Nouveau `ramgf100.c`: `HALF_FBPA` converts a 64-bit FBPA (`2 LTCs / 2×32-bit DRAM`) into a **32-bit FBPA (`1 LTC / 1×32-bit DRAM`)** — as shipped on RTX 2080 Ti (352-bit / 11 GB) and RTX 4050 (96-bit / 6 GB).
   - Mixed-memory partitioning computes `lcomm = min_fbp(size_fbp / ltcs_fbp)` and `lower = lcomm * total_ltcs`. A `0 MiB` FBP forces `lcomm = 0`, collapsing the interleaved Vidmem region to zero.
4. **`L2CACHE_ONLY_MODE` (`mem_mgr_gm107.c`) Is Whole-GPU Bring-Up Only:**
   - Disables all GDDR6 across the entire GPU and uses the 3–4 MB L2 cache as the sole framebuffer (4 KB pages only). It cannot mix one DRAM-less FBP with 6 GB GDDR6 on the remaining three FBPs.

---

## 3. Theoretical BGA Hardware Mod Blueprint (For Board Modders / Repair Engineers)

Hardware modders still perform GDDR6 BGA upgrades on Turing cards (`RTX 2060` / `2070` / `2080`). Before buying memory chips or reballing an RTX 2060 `TU104-150`, **always check the silicon defect fuses first** so you don't solder onto a wafer-defective partition.

### Step A — Pre-Solder Silicon Screening (Read-Only BAR0 Check)
Check the exact registers on your card (e.g., via `ssdiag` or read-only BAR0 dump):
1. Identify which `FBP` bit `n ∈ {0..3}` is disabled in `OPT_FBP_DISABLE (0x21364)` (different `TU104-150` boards disable different FBPs — e.g., `FBP2 = 0x4` on EVGA 2060 KO, `FBP3 = 0x8` on Palit GamingPro OC).
2. Read the **four defect masks**:
   - `OPT_FBP_DEFECTIVE (0x215cc)` — bit `n` **must be `0`**
   - `OPT_FBPA_DEFECTIVE (0x215d0)` — bit `n` **must be `0`**
   - `OPT_FBIO_DEFECTIVE (0x215d4)` — bit `n` **must be `0`**
   - `OPT_ROP_L2_DEFECTIVE (0x215e8)` & `OPT_ROP_L2_DISABLE_CP (0x212e4)` — inspect the **2 bits** corresponding to `FBPn`: bits `2*n` (lower LTC) and `2*n + 1` (upper LTC).
3. Physically inspect the PCB around the two unpopulated GDDR6 footprints for `FBPn`:
   - Confirm BGA pads are routed to the GPU package (not no-connects), check whether memory power rails (`FBVDDQ`) and missing decoupling capacitors / termination resistors / pull-ups are populated or easy to restore.

### Step B — Two Theoretical Mod Paths (Untested)

#### Path 1: Both LTCs in `FBPn` Clean (`DEF = 0` on both bits `2n` and `2n+1`) → **256-bit / 8 GB (or 16 GB) / 64 ROP / 4 MB L2**
- **Hardware:** Solder **2× matching GDDR6 packages** (same vendor/density/speed grade as existing chips, e.g., 2× 1 GB Samsung GDDR6 for 8 GB total, or swap all 8× to 2 GB for 16 GB) + restore missing SMD passives on `FBPn`.
- **VBIOS / Straps:** Standard 256-bit `TU104` memory-training / VBIOS compatibility (e.g., matching GDDR6 strap + VBIOS memory table supporting 4 FBPs; note NVIDIA Falcon signature verification on Turing requires either an official compatible 256-bit `TU104` VBIOS or a board with compatible memory strap/timing entries).
- **Volatile UEFI Two-Pass FLR Fuse Override (no OTP burn needed):**
  - Clear bit `n` in `OPT_FBP_DISABLE (0x21364)`, `OPT_FBPA_DISABLE (0x21368)`, `OPT_FBIO_DISABLE (0x2136c)` (and their `CTRL_OPT_*` mirrors).
  - Clear bits `2n` and `2n+1` in `OPT_ROP_L2_DISABLE (0x212c4)` (and `CTRL_OPT_ROP_L2_FBPn`).
  - Trigger **Two-Pass PCIe FLR** so VBIOS DevInit runs GDDR6 link training on all 4 FBPAs (`RING_ENUM_FBP = 4`, `RING_ENUM_LTC = 8`, `FBPA0..3 CSTATUS = 0x800` each → `8192 MiB`, `256-bit`, `64 ROP`, `4 MB L2`).

#### Path 2: One LTC Defective, One LTC Clean (like our sample: `LTC6` `DEF=1`, `LTC7` `DEF=0`) → **224-bit / 7 GB / 56 ROP / 3.5 MB L2 (`HALF_FBPA`)**
- **Hardware:** Solder **1× GDDR6 package** ONLY onto the subpartition wired to the **healthy** LTC (`subp0` for even bit `2n`, `subp1` for odd bit `2n+1`) + restore its SMD passives.
- **Volatile UEFI Two-Pass FLR Fuse Override:**
  - Clear bit `n` in `OPT_FBP_DISABLE (0x21364)`, `OPT_FBPA_DISABLE (0x21368)`, `OPT_FBIO_DISABLE (0x2136c)`.
  - **Set bit `n` in `OPT_HALF_FBPA_ENABLE (0x2149c)`** (and `CTRL_OPT_HALF_FBPA 0x21800`) so `FBPn` trains as a single 32-bit half-width channel.
  - Clear ONLY the healthy LTC bit (`2n` or `2n+1`) in `OPT_ROP_L2_DISABLE (0x212c4)` while **keeping the defective LTC bit set (`1`)**!
  - Trigger **Two-Pass PCIe FLR** → `RING_ENUM_FBP = 4`, `RING_ENUM_LTC = 7`, `STATUS_OPT_HALF_FBPA = (1 << n)`, `224-bit / 7 GB / 56 ROP / 3.5 MB L2`.
- **Caveats for Path 2:** No retail 7 GB / 224-bit `TU104` VBIOS exists, so VBIOS memory-table / `HALF_FBPA` subpartition selection (especially when the healthy half is `subp1` / upper bit `2n+1` rather than `subp0`) may require testing whether stock Turing DevInit trains an upper-only `HALF_FBPA` channel cleanly.

---

## 4. Complete Audit of All Other Units on `TU104-150-A1` (vs Uncut `TU104-450` RTX 2080 SUPER)

| Block | Live `TU104-150` State | Full `TU104-450` State | Software-Unlockable? |
| :--- | :--- | :--- | :--- |
| **Compute (GPC/TPC/SM)** | `44/48 SM` (`6/6 GPC`, `22/24 TPC`) via Two-Pass FLR | `48/48 SM` | **Maxed** (remaining 2 TPCs confirmed hard-defective in 3D) |
| **Tensor FP16→FP32** | `SS0=0x88888888, SS1=0x8` (`77.83 TFLOPS`) | `1/2` rate stock, `2×` unlocked | **Maxed** |
| **Active FBP0–2 L2 Slices** | `24/24` slices (`3,072 KB`, `0x44` per LTC) | `32/32` slices (`4,096 KB`) | **0 disabled** inside active FBPs |
| **Active FBP0–2 ROPs** | `48/48` ROPs (`STATUS_OPT_ROP_L2_FBP0..2 = 0`) | `64/64` ROPs | **0 disabled** inside active FBPs |
| **`FBP3` (`LTC6, LTC7`)** | `LTC6` `DEF=1`, `LTC7` `DEF=0`, empty PCB pads | Active | **Hardware BGA mod only** (Section 3) |
| **`NVDEC1`** | `OPT_NVDEC (0x21378)=0x6`, `DEF=0`, `CP=0`, RM gate `0x21200=0` | `OPT_NVDEC=0x0` (2 NVDECs on Quadro RTX 4000/5000 & T4) | **Clean unfused candidate** (untested live; requires clearing `0x21378` bit 1 + `0x21200` bit 0 + `NV_PMC_ENABLE[16]` / FLR) |
| **`NVENC`** | `OPT=0x0`, `STAT (0x21d68)=0x2` (1/1 physical) | Identical (`1/1` physical) | **Already 100% active** |
| **Copy Engines (`CE`)** | `5/5` LCEs (`0x1f`, `PTOP 0x22444 = 5`) | Identical | **No hardware fuse** |
| **`NVLINK`** | `OPT (0x21684)=0x1`, `DEF=0`, `STAT (0x21db8)=0x1` | `0x0` | Clean fuse, physically useless without PCB NVLink fingers |
| **`NVJPG` / standalone `OFA`** | Absent (`0xbadf5040` / not in `PTOP_DEVICE_INFO`) | Absent on `TU104` | Not on die (Turing Optical Flow runs on NVENC) |

---

## Primary References
- `NVIDIA/open-gpu-doc`: `manuals/turing/tu104/{dev_top,pri_mmu_hub,dev_ce}.ref.txt`, `pascal/gp100-fbpa.txt`
- `NVIDIA/open-gpu-kernel-modules`: `turing/tu102/{dev_fuse,dev_fb,dev_fbpa,dev_ltc}.h`, `mem_mgr_gm107.c` (`L2CACHE_ONLY_MODE`), `kernel_ce_tu102.c`
- `OE4T/linux-nvgpu`: `hw/tu104/hw_{proj,top,fuse,fb,fbpa,ltc,ce,pnvdec,pri_ringmaster}_tu104.h`, `hal/{fb,fbpa,ltc,cbc,ce}/*_tu104.c`
- Linux Nouveau (`torvalds/linux`): `drivers/gpu/drm/nouveau/nvkm/subdev/fb/{ramgm200.c,ramgf100.c,tu102.c}`, `nvkm/engine/gr/{gm200.c,tu102.c}`
- NVIDIA Patent `US20150149713A1` (*"Memory interface design"*)
- [`physicsdolphin/nv-uefi-unlocker`](https://github.com/physicsdolphin/nv-uefi-unlocker) (`docs/cold-values.md`, `docs/evidence/issue351-2080super-z390-rebar-ab/`, `docs/evidence/ada-trim-layers/`)
