**English** | [Русский](README.ru.md)

# World's First Pure-Software Volatile Unlock of Whole-Disabled `GPC0` on NVIDIA Turing (`TU104`)

[![Upstream Merged](https://img.shields.io/badge/Upstream-Merged%20in%20v2.3.0--rc7-2ea043?style=flat&logo=github)](https://github.com/physicsdolphin/nv-uefi-unlocker/releases/tag/v2.3.0-rc7)
[![Field Validated](https://img.shields.io/badge/Field%20Validated-PR%20%23447%20(30%20%E2%86%92%2044%20SM)-1f6feb?style=flat)](https://github.com/physicsdolphin/nv-uefi-unlocker/pull/447)
[![100% Volatile](https://img.shields.io/badge/Safety-100%25%20Volatile%20%7C%20No%20OTP%2FVBIOS%20Writes-0969da?style=flat)](#verified-live-hardware-results)
[![ssdiag workbench](https://img.shields.io/badge/Companion%20Tool-ssdiag%20workbench-8957e5?style=flat)](https://tamat21.github.io/nv-ssdiag-analyzer/)
[![License: GPL-2.0](https://img.shields.io/badge/License-GPL--2.0-lightgrey?style=flat)](LICENSE)

> **World's first pure-software, 100% volatile awakening of a whole-disabled Graphics Processing Cluster (`GPC0`) on NVIDIA Turing silicon** — achieved via **Two-Pass PCIe FLR** in UEFI, with **no VBIOS flashing, no soldering, and no OTP fuse writes**.
>
> **Adopted & Field-Validated Upstream ([#415](https://github.com/physicsdolphin/nv-uefi-unlocker/issues/415), [`v2.3.0-rc7`](https://github.com/physicsdolphin/nv-uefi-unlocker/releases/tag/v2.3.0-rc7)):** Confirmed by `@physicsdolphin` as *"the first whole-GPC Turing revival"* (and independently reproduced on a `TU106` negative control), integrated into mainline [`physicsdolphin/nv-uefi-unlocker`](https://github.com/physicsdolphin/nv-uefi-unlocker) **`v2.3.0-rc7`** as generic **`gpc_unlock = all-off` / `GPCx` + `tpc_unlock = all-off`** across **`FLReset+` Turing GPUs** (**RTX 20 `TU102/TU104/TU106`** and **GTX 16 / T-series / CMP `TU116/TU117`**), and **field-validated end-to-end on live `TU104-150` hardware** (`30 → 44 SM`, `6/6 GPC`, `2× Tensor`, `Quadro`, `ReBAR 8 GiB`, `CANARY intact`, `0` errors).

Built as a clean, opt-in patch on top of [`physicsdolphin/nv-uefi-unlocker`](https://github.com/physicsdolphin/nv-uefi-unlocker). Upstream `nv-uefi-unlocker` (`v2.3.0-rc5`) previously documented whole-GPC topology latches as impossible to refresh from EFI/runtime; this method proves that **overriding fuse shadows in Pass 1 followed by a clean PCIe Function-Level Reset (FLR) preserves `EN_SW_OVERRIDE=1` and all fuse shadows while forcing stock VBIOS DevInit to re-enumerate the full 6-GPC PRI ring**, followed by Pass 2 FWSEC + Booter re-ignition.

### Origin & Research Background

This method is the result of **~2 months of iterative research and reverse engineering**: starting from early live GPU register, VBIOS, and GSP firmware dumps, mapping Turing's floorsweeping fuse planes (`OPT_*` / `CTRL_OPT_*` / `STATUS_OPT_*`), PRI-ring enumeration (`RING_ENUM_GPC`, `PPRIV`, `PXBAR`), VBIOS DevInit thermal tables (`THERM_206F0`, `THERM_206E4`), and hardware reset domains (`PGRAPH` reset, decoupled `SBR`, `SW_RESET`, and `PCIe FLR`) — culminating in the verified Two-Pass PCIe FLR breakthrough on live retail silicon.

### Verified Live Hardware Results

Tested on a retail **Palit GeForce RTX 2060 GamingPro OC 6 GB (`TU104-150-A1`, PCI ID `10DE:1E89`)**:
- **Cores:** `30 SM / 1,920 CUDA / 120 TMU / 30 RT` → **`44 SM / 2,816 CUDA / 176 TMU / 44 RT`** (**`+46.7%` cores**, surpassing RTX 2070 SUPER's 40 SM)
- **Active GPCs:** `5/6` (`GPC0` completely disabled at cold boot) → **`6/6` GPCs live** (`22/22` healthy TPCs enabled; both factory `[DEF]` TPCs isolated and kept disabled)
- **Tensor FP16→FP32 (WMMA):** `29.76 TFLOPS` (stock) / `31.74 TFLOPS` (stock OC) → **`77.83 TFLOPS` (`2.62×`)**
- **Unigine Superposition (1080p Medium):** `14,912` (stock) → `17,494` (44 SM stock clocks, `+17.3%`) → **`18,889`** (44 SM + OC, **`+26.7%` vs stock**, **`+17.7%` vs stock OC**)
- **Stability:** **0 errors** in **OCCT 3D Adaptive (Extreme)** (`04:27` at `218.5 W`) and **0 `nvlddmkm` resets**

> [!IMPORTANT]
> **100% Volatile & Reversible Safety Invariants:**
> - `FUSE_WDATA` (`0x2100c`) is **never written**.
> - `CMD_WRITE` / OTP fuse burning is **never issued**.
> - VBIOS flash ROM is **never modified**.
> - A **full cold power-off** (shutdown for ~5 seconds) completely clears `EN_SW_OVERRIDE` and returns the GPU to 100% factory stock (`30 SM / 1,920 CUDA`).
> - Note: a warm reboot preserves `EN_SW_OVERRIDE` across FLR/reset; always cold power-off to revert to stock or switch profiles.
> - **Experimental / Use at your own risk:** unlocking additional SMs increases current draw on VRM stages originally sized for the stock SKU. Always test on a USB flash drive first before installing on an ESP, monitor GPU/VRM temperatures, and stay within safe Power Limits.

---

## Supported & Candidate GPUs

The **Two-Pass PCIe FLR** mechanism applies across **NVIDIA Turing GPUs** that have a **whole-disabled GPC** (`STATUS_OPT_GPC != 0`), Row-0/1 fuse-shadow re-sense, **and hardware PCIe Function-Level Reset capability (`PCIe DEVCAP` bit 28 = `1` / `FLReset+`)**.

- **This repository (`patches/tu104-gpc0-flr.patch`):** Original hardware-verified PoC targeting `TU104` / `TU102` / `TU106` (`FLReset+`) with `GPC0` disabled.
- **Upstream mainline ([`nv-uefi-unlocker` #415](https://github.com/physicsdolphin/nv-uefi-unlocker/issues/415), shipped in [`v2.3.0-rc7`](https://github.com/physicsdolphin/nv-uefi-unlocker/releases/tag/v2.3.0-rc7)):** Generalized **`gpc_unlock = GPCx`** / **`gpc_unlock = all-off`** supporting **any** disabled `GPCx`, automatic 2/3-PES mask width, ReBAR/Quadro re-apply, and **GTX 16 (`TU116`/`TU117`)** (single clean FLR without needing FEAT Pass 2).

| GPU / Family | Die | Status | Notes |
| :--- | :---: | :--- | :--- |
| **RTX 2060 6 GB (`10DE:1E89`, `GPC0` off)** | `TU104-150` | **Verified live** | Tested on Palit GamingPro OC (`FLReset+`): **`30 → 44 SM`** (`6/6 GPC`, `2,816 CUDA`, `2× Tensor`), OCCT `0` errors |
| **RTX 2060 KO / other salvaged RTX 2060 (`GPCn` off, e.g. `GPC3`)** | `TU104-150` | **Supported (upstream `gpc_unlock`)** | Requires `FLReset+`; in this PoC patch, change bit mask + `OPT_PES_GPCn_DIS` in `src/exp_gpc0.rs`; upstream handles any `GPCx` automatically |
| **RTX 2060 / 2060 SUPER / CMP 40HX (if whole `GPCn` off)** | `TU106` | **Supported (upstream `gpc_unlock`)** | `die_id = 0x166`; FLR shadow preservation independently verified on full-die `TU106` RTX 2070 by `@physicsdolphin`; 3-bit PES mask `0x7` auto-derived in mainline |
| **Quadro RTX / CMP 50HX / `FLReset+` `TU102` (whole `GPCn` off)** | `TU102` | **Supported if `FLReset+` (upstream `gpc_unlock`)** | `die_id = 0x162`, 3-bit PES mask `0x7`; check both `STATUS_OPT_GPC` (`ssdiag`) **and** `PCIe DEVCAP` bit 28 = `1` (`FLReset+`, as verified on retail RTX 2080 Ti `0x10008de1`) |
| **Tesla T10 (`10DE:1E37`, `FLReset-`)** | `TU102` | **Whole-GPC FLR not supported** | Tested by `@physicsdolphin` across 4 cards: endpoint `PCIe DEVCAP = 0x00648de1` (bit 28 = `0`, **`FLReset-`**). Parent-port **SBR cannot replace FLR** (SBR wipes `EN_SW_OVERRIDE` & fuse shadows back to factory). Standard `tpc_unlock` on active GPCs still works |
| **GTX 1650 (salvaged `TU116`), CMP 30HX (if whole `GPCn` off)** | `TU116` | **Supported if `FLReset+` (upstream `gpc_unlock`)** | Handled via upstream's clean post-Gen3 FLR path (no FEAT Pass 2 needed since GTX 16 has no Tensor SS clamp) |
| **GTX 1630 (`8/16 SM`), GTX 1650, NVIDIA T400 (`6/16 SM`) / T600** | `TU117` | **Supported if `FLReset+` (upstream `gpc_unlock`)** | High probability of whole-disabled GPC on cut-down `TU117` SKUs; uses upstream clean FLR path (no Pass 2 needed) |
| **RTX 2070 / 2070 SUPER / 2080 / 2080 Ti / GTX 1650S / 1660 / 1660S (all GPCs active)** | `TU10x` / `TU11x` | **Use standard `tpc_unlock`** | When every GPC is already active (`STATUS_OPT_GPC = 0`) and only individual TPCs are `[OFF]`, standard `nv-uefi-unlocker` (`tpc_unlock = all-off`) unlocks them directly |
| **RTX 30 (Ampere)** | `GA10x` | **Not supported** | Blocked by hardware gate `SECURE_FUSE_RESENSE_DISABLE (0x821058) = 1`, which disables Row-0/1 re-sense |
| **RTX 40 (Ada) & RTX 50 (Blackwell)** | `AD10x` / `GB20x` | **Not supported** | Different fuse/floorsweep architecture; Ada uses upstream `nv-uefi-unlocker`'s separate `OVR` race path for `RECONF` TPCs |
| **GTX 10 (Pascal) & older** | `GP10x` | **Not supported** | No Turing/Ampere/Ada Booter/FWSEC PLM path (hardware BROM per-Falcon auth + 256 B DMA cap) |

---

## Quick Glossary: What Are GPC, TPC, SM, CUDA, TMU & ROP?

Newcomers often mix up compute blocks and memory partitions when reading `ssdiag` matrices or GPU-Z. Here is how an NVIDIA GPU die is organized:

```text
GPU Die (Silicon)
├── Compute side (recovered by software unlock)
│   └── GPC (Graphics Processing Cluster — large compute block holding 4–8 TPCs)
│       └── TPC (Texture Processing Cluster — smallest switchable cell in ssdiag, 1 TPC = 2 SMs)
│           └── SM (Streaming Multiprocessor — compute engine holding actual cores)
│               ├── CUDA Cores ("Shaders" in GPU-Z): 64/SM on Turing, 128/SM on Ampere/Ada/Blackwell
│               ├── TMUs (Texture Mapping Units): 4/SM (scales directly with unlocked SMs)
│               ├── RT Cores (Ray Tracing): 1/SM (scales directly with unlocked SMs)
│               └── Tensor Cores (AI / DLSS): 8/SM on Turing, 4/SM on Ampere/Ada (+ 2× FP16→FP32 rate)
└── Memory side (physically wired to GDDR6 chips on the PCB — NOT changed by GPC/TPC unlock)
    └── FBP (Frame Buffer Partition — GDDR6 memory controller + L2 cache + ROPs)
```

| Term / Tag | Plain-English Meaning |
| :--- | :--- |
| **`GPC`** | Major compute cluster (e.g. `TU104` has `6 GPCs`). Waking a **whole-disabled GPC** on Turing requires Two-Pass PCIe FLR (`gpc_unlock` + `tpc_unlock` in `v2.3.0-rc7+` with `FLReset+`). |
| **`TPC`** | Each cell in the `ssdiag` matrix. **1 TPC = 2 SMs** = **128 CUDA** on Turing (`256 CUDA` on Ampere/Ada/Blackwell). |
| **`SM`** | Core compute unit inside a TPC. CUDA cores, TMUs, RT cores, and Tensor cores are wired inside the SM — you cannot enable CUDA cores separately from their SM/TPC. |
| **`FBP` / `ROP` / `L2` / `VRAM`** | Memory & pixel-output subsystem wired directly to physical GDDR6 chips. Software GPC/TPC unlock boosts `SM / CUDA / TMU / RT / Tensor`, while VRAM size, bus width, L2, and ROPs remain stock. |
| **`[ON]` / `[OFF]` / `[DEF]` / `[REC]`** | **`[ON]`** = active at stock; **`[OFF]`** = healthy harvest cut (safe Turing unlock target); **`[DEF]`** = factory silicon defect (keep disabled — protected by `all-off`); **`[REC]`** = Ada `RECONF` cut (`--ovr-race` target). |

> **Tip:** Want to inspect your own `ssdiag.txt` or `loader.log` visually, generate a safe `tx.ini`, and strip personal disk/GUID data in 1 click? Try **[`ssdiag workbench`](https://tamat21.github.io/nv-ssdiag-analyzer/)** ([source](https://github.com/Tamat21/nv-ssdiag-analyzer), 100% local in-browser, EN/RU).

---

## 1. Silicon Floorplan (Before vs After)

Retail RTX 2060 `TU104-150-A1` boards use a salvaged `TU104` die (up to 6 GPCs × 4 TPCs = 24 TPCs / 48 SM). On this sample, `GPC0` was whole-disabled in fuses, one healthy `[OFF]` TPC was disabled on each of `GPC1..3`, and two TPCs carried factory defect flags (`[DEF]`):

| Cluster | Stock (30 SM / 5 GPC) | Stage 1 Standard Unlock (36 SM / 5 GPC) | **Stage 2 Two-Pass FLR (44 SM / 6 GPC)** |
| :--- | :--- | :--- | :--- |
| **`GPC0`** | `[OFF] [OFF] [OFF] [OFF]` — **0 SM (GPC disabled)** | `[OFF] [OFF] [OFF] [OFF]` — 0 SM (GPC disabled) | **`[ ON] [ ON] [ ON] [ ON]` — 4 TPC / 8 SM (ALIVE!)** |
| **`GPC1`** | `[OFF] [ ON] [ ON] [ ON]` — 3 TPC / 6 SM | `[ ON] [ ON] [ ON] [ ON]` — 4 TPC / 8 SM | **`[ ON] [ ON] [ ON] [ ON]` — 4 TPC / 8 SM** |
| **`GPC2`** | `[OFF] [ ON] [ ON] [ ON]` — 3 TPC / 6 SM | `[ ON] [ ON] [ ON] [ ON]` — 4 TPC / 8 SM | **`[ ON] [ ON] [ ON] [ ON]` — 4 TPC / 8 SM** |
| **`GPC3`** | `[OFF] [ ON] [ ON] [ ON]` — 3 TPC / 6 SM | `[ ON] [ ON] [ ON] [ ON]` — 4 TPC / 8 SM | **`[ ON] [ ON] [ ON] [ ON]` — 4 TPC / 8 SM** |
| **`GPC4`** | `[DEF] [ ON] [ ON] [ ON]` — 3 TPC / 6 SM | `[DEF] [ ON] [ ON] [ ON]` — 3 TPC / 6 SM | **`[DEF] [ ON] [ ON] [ ON]` — 3 TPC / 6 SM** |
| **`GPC5`** | `[ ON] [DEF] [ ON] [ ON]` — 3 TPC / 6 SM | `[ ON] [DEF] [ ON] [ ON]` — 3 TPC / 6 SM | **`[ ON] [DEF] [ ON] [ ON]` — 3 TPC / 6 SM** |
| **Total** | **15 TPC / 30 SM / 1,920 CUDA** | **18 TPC / 36 SM / 2,304 CUDA** | **22 TPC / 44 SM / 2,816 CUDA (+46.7%)** |

---

## 2. Before & After Benchmarks

**Testbed:** Palit GeForce RTX 2060 GamingPro OC 6 GB (`TU104-150-A1`, `10DE:1E89`, Samsung GDDR6 192-bit, VBIOS `90.04.63.00.F7`), Intel Core i3-10105F, 16 GB DDR4-2667, ASRock B460M Pro4 (`BAR1 = 8192 MiB`), Windows 11 25H2 (build 26200), NVIDIA Driver `621.47`.

### Compute & 3D Progression

| Configuration | Active SMs / CUDA | FP32 Compute | Tensor WMMA (FP16→FP32) | Superposition 1080p Med | Min / Avg / Max FPS | Max GPU Temp | Gain vs Stock |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **Stock RTX 2060** (190 W) | 30 SM / 1,920 | `7.42 TFLOPS` | `29.76 TFLOPS` | `14,912` | `— / 111.54 / 142.02` | `67 °C` | Baseline |
| **Stock + OC** (`+120/+1000`, PL 105%) | 30 SM / 1,920 | `7.88 TFLOPS` | `31.74 TFLOPS` | `16,050` | `— / 120.05 / 153.58` | `69 °C` | `+7.6%` |
| **Stage 1 (5 GPC, no OC)** | 36 SM / 2,304 | `8.45 TFLOPS` | `71.82 TFLOPS` (`2.41×`) | — | — | — | — |
| **Stage 2 (6 GPC `GPC0`, no OC)** | **44 SM / 2,816** | **`9.82 TFLOPS`** (`+32.3%`) | **`77.83 TFLOPS`** (`2.62×`) | **`17,494`** | `— / 130.85 / 168.68` | `71 °C` | **`+17.3%`** |
| **Stage 2 + OC** (`+120/+1000`, PL 105% / 199.5 W) | **44 SM / 2,816** | — | — | **`18,840`** | `99.83 / 140.91 / 183.75` | `73 °C` | **`+26.3%`** (`+17.4%` vs Stock OC) |
| **Stage 2 + OC** (`+120/+1000`, PL 115% / 218.5 W) | **44 SM / 2,816** | — | — | **`18,889`** | **`108.98`** / `141.28` / `183.97` | `76 °C` | **`+26.7%`** (`+17.7%` vs Stock OC) |

> Raising Power Limit from `105%` (`199.5 W`) to `115%` (`218.5 W`) eliminated power-limit clock dips under peak scenes (holding a flat `2010 MHz` in Superposition and raising **Min FPS by `+9.2%`**, from `99.83` to `108.98`).

### Benchmark & Stability Proof

| Stock 30 SM (`14,912`) | Stock 30 SM + OC (`16,050`) |
| :---: | :---: |
| ![Stock 30 SM](assets/1_stock_30sm_14912.png) | ![Stock 30 SM OC](assets/2_stock_30sm_oc_16050.png) |

| 44 SM (`GPC0` Unlocked, No OC — `17,494`) | 44 SM + OC PL 105% (`18,840`) |
| :---: | :---: |
| ![44 SM No OC](assets/3_44sm_17494.png) | ![44 SM OC PL105](assets/4_44sm_oc_18840.png) |

| 44 SM + OC PL 115% (`18,889`, Min FPS `108.98`) | OCCT 3D Adaptive Extreme (`04:27`, `0` Errors, PL 115%) |
| :---: | :---: |
| ![44 SM OC PL115](assets/5_44sm_oc_pl115_18889.png) | ![OCCT 44 SM Pass](assets/6_occt_44sm_pl115_pass.png) |

### GPU-Z Verification & Core Count Breakdown (`1,920` → `2,304` → `2,816` CUDA)

| Stage 1: Standard TPC Unlock (`5/6 GPC`, `GPC0` OFF) — `36 SM / 2,304 CUDA / 144 TMUs` *(stock clocks)* | **Stage 2: This Method — Two-Pass FLR (`6/6 GPC`, `GPC0` ON) — `44 SM / 2,816 CUDA / 176 TMUs`** *(OC + PL 115%)* |
| :---: | :---: |
| <img src="assets/7_gpuz_36sm_2304_stage1.png" width="330" alt="GPU-Z 2.72.0 Stage 1 standard unlock 36 SM 2304 Unified 144 TMUs without GPC0" /> | <img src="assets/8_gpuz_44sm_2816.png" width="330" alt="GPU-Z 2.72.0 Stage 2 Two-Pass FLR GPC0 unlock 44 SM 2816 Unified 176 TMUs" /> |

| Hardware Unit | Stock RTX 2060 (`TU104-150`, `5/6 GPC`) | Stage 1: Standard TPC Unlock (`5/6 GPC`, `GPC0` OFF) | **Stage 2: Two-Pass FLR `GPC0` Unlock (`6/6 GPC`, `GPC0` ON)** | Total Gain vs Stock |
| :--- | :---: | :---: | :---: | :---: |
| **Active GPCs** | `5 / 6` (`GPC0` off) | `5 / 6` (`GPC0` still off) | **`6 / 6`** (`RING_ENUM_GPC = 6`, `GR_TOPO = 0x06030006`) | **`+1 GPC`** |
| **TPCs / SMs** | `15 TPC` / `30 SM` | `18 TPC` / `36 SM` | **`22 TPC` / `44 SM`** (all 44 `%smid` `0..43` verified) | **`+14 SM` (`+46.7%`)** |
| **CUDA Cores (GPU-Z Shaders)** | `1,920 Unified` | `2,304 Unified` *(RTX 2070 count)* | **`2,816 Unified`** *(above RTX 2070 SUPER's `2,560`)* | **`+896 CUDA` (`+46.7%`)** |
| **TMUs (GPU-Z)** | `120` | `144` | **`176 TMUs`** (`340.9 GTexel/s` @ OC) | **`+56 TMUs`** |
| **RT Cores** | `30` | `36` | **`44 RT Cores`** | **`+14 RT`** |
| **Tensor Cores** | `240` (`0.5×` rate) | `288` (`2×` rate, `71.82 TFLOPS`) | **`352 Tensor`** (**full `2×` rate**, `77.83 TFLOPS`) | **`+112` + `2.62×` speed** |
| **ROPs / L2 / VRAM (GPU-Z)** | `48` / `3 MB` / `6144 MB 192-bit` | `48` / `3 MB` / `6144 MB 192-bit` | `48 ROPs` / `3 MB L2` / `6144 MB 192-bit` (`ReBAR Enabled`) | Unchanged (3 FBPs) |

> **Important notes so nobody gets confused reading GPU-Z:**
> - **Why `Name` still says `NVIDIA GeForce RTX 2060` (`Device ID: 10DE 1E89`, `BIOS 90.04.63.00.F7`):** No VBIOS flash or PCI ID spoofing is used — the unlock is 100% volatile/reversible, so Windows and GPU-Z keep the factory card name while natively reporting the unlocked **`2816 Unified`** shaders and **`48 / 176`** ROPs/TMUs.
> - **Why two screenshots (`2304` vs `2816`) are shown:** `2304 Unified / 144 TMUs` (`36 SM`) is **Stage 1** (ordinary `GPC1..5` TPC unlock *before* waking `GPC0`). **`2816 Unified / 176 TMUs` (`44 SM`)** is **Stage 2** (**this Two-Pass PCIe FLR method** with `GPC0` awake — `+512 CUDA / +32 TMUs` directly from `GPC0`, confirmed straight inside GPU-Z `2.72.0` as well as `nvapi64`, `nvcuda`, and `ssdiag`).
> - **Why VRAM / Bus / ROPs stay `6144 MB / 192-bit / 48 ROPs`:** The retail 6 GB PCB only has 6 GDDR6 chips (3 FBPs) physically populated; the other 2 memory sites are empty.
> - **Why clocks on the `2816` screenshot show `1472 / 2000 / 1937 MHz` (`Default: 1365 / 1750 / 1830 MHz`):** The daily MSI Afterburner OC profile (`+107 MHz` core / `+1000 MHz` effective GDDR6, PL 115%) is active; default VBIOS clocks remain unchanged.

---

## 3. Factory `[DEF]` TPC Isolation Proof (Why 44 SM Is the Physical Maximum)

Using volatile overrides via a test USB stick, both factory-flagged `[DEF]` TPCs were also individually enabled and tested to verify whether they were artificially disabled or genuinely defective silicon:

| Test Config | Extra TPC Enabled | CUDA FP32 / Tensor (`%smid` check) | OCCT 3D Adaptive (Extreme) | Verdict |
| :--- | :--- | :--- | :--- | :--- |
| **`48 SM` (24 TPC)** | `GPC4.TPC0` + `GPC5.TPC1` | **PASS** (`12.48` / `100.21 TFLOPS`, 48/48 `%smid`, `0` CUDA errs) | **CRASH** at 5–6 s (`11× nvlddmkm #153`) | Unstable in 3D |
| **`46 SM` (23 TPC)** | `GPC4.TPC0` only | — | **CRASH** at 5 s (`3× nvlddmkm #153`) | **Confirmed hard 3D defect** |
| **`46 SM` (23 TPC)** | `GPC5.TPC1` only | — | **`5,224` errors in 15 s** (no crash) | **Confirmed 3D/TMU/cache defect** |
| **`44 SM` (22 TPC)** | **None (`all-off` only)** | **PASS** (`9.82` / `77.83 TFLOPS`, 44/44 `%smid`, `0` errs) | **PASS (`0` errors, `04:27` @ `218.5 W`)** | **100% healthy physical maximum** |

Raw JSON verification captures are archived in [`evidence/`](evidence/).

---

## 4. Technical Deep-Dive: Why Two-Pass PCIe FLR Works

### Why Standard Fuse Overrides Cannot Wake a Whole-Disabled `GPC0`
When a Turing `TU104` boots with `OPT_GPC_DISABLE = 0x1` (`GPC0` disabled), VBIOS GFW/DevInit initializes the PRI ring, `PGRAPH` topology, `PPRIV`, `PXBAR`, and `THERM` GPC masks for **5 GPCs only**:
- `RING_ENUM_GPC = 5`, `GR_TOPO = 0x06030005`, `THERM_206F0 = 0x3e`, `PPRIV_GPC5 = 0xbadf2025`.
- Simply clearing `OPT_GPC_DISABLE = 0` and `OPT_PES_GPC0 = 0` in the fuse shadow registers **after** DevInit has already enumerated the PRI ring leaves `GPC0` unreachable on the PRI bus (`0xbadf2025`) — the OS driver still sees 5 GPCs or hangs on invalid PRI accesses.

### The Two-Pass PCIe FLR Mechanism (`src/exp_gpc0.rs`)
The key architectural finding is that **a clean PCIe Function-Level Reset (FLR) on Turing `TU104` preserves `EN_SW_OVERRIDE = 1` and all overridden fuse shadow registers (`OPT_GPC_DISABLE`, `OPT_PES_GPC0`, `OPT_TPC_GPC0..5`), while forcing stock VBIOS GFW/DevInit to re-run from scratch with all 6 GPCs visible**:

```mermaid
flowchart TD
    A["Cold Boot (5 GPC / 30 SM):<br/>STAT_GPC=0x1, RING_ENUM_GPC=5"] --> B["Pass 1: Standard nv-uefi-unlocker<br/>Open FUSE PLMs (doors328) + Booter"]
    B --> C["Re-sense Row-0/1 + Set EN_SW_OVERRIDE=1<br/>Write OPT_GPC=0, OPT_PES_GPC0=0,<br/>Safe OPT_TPC0..5 (preserving DEF|CP masks)"]
    C --> D["Issue Clean PCIe FLR (tb::flr_phase)<br/>Fuse shadows SURVIVE FLR!"]
    D --> E["Stock VBIOS GFW/DevInit Re-runs in 6-GPC Mode<br/>RING_ENUM_GPC=6, GR_TOPO=0x06030006,<br/>THERM_206F0=0x3f, PPRIV_GPC5=0, INTR=0"]
    E --> F["Pass 2: Re-arm BME + Re-ignite FWSEC & Booter<br/>Restore SS0=0x88888888, SS1=0x8 (2x Tensor)"]
    F --> G["NATIVE-GOP Recovery + Chainload Windows<br/>44 SM / 2,816 CUDA + 2x Tensor Live!"]
```

### Exact Verified Register Transitions (from [`evidence/flr_run3_loader.sanitized.log`](evidence/flr_run3_loader.sanitized.log))

| Register / Field | `PRE` (Cold Boot) | `AFTER-FUSE` | `POST-FLR` | `POST-PASS2` (Handoff) |
| :--- | :---: | :---: | :---: | :---: |
| `EN_SW_OVERRIDE` | `0x1` | `0x1` | **`0x1` (survived!)** | `0x1` |
| `STAT_GPC` / `OPT_GPC` | `0x1` / `0x1` | `0x0` / `0x0` | **`0x0` / `0x0`** | `0x0` / `0x0` |
| `STAT_PES0` / `OPT_PES0` | `0x7` / `0x3` | `0x4` / `0x0` | **`0x4` / `0x0`** | `0x4` / `0x0` |
| `PTOP_FS` | `0x3f` | `0x1d` | **`0x1d`** | `0x1d` |
| `THERM_206F0` (GPC mask) | `0x3e` (5 GPC) | `0x3e` | **`0x3f` (6 GPC!)** | **`0x3f`** |
| `THERM_206E4` | `0xc98` | `0xc98` | **`0xe48`** | **`0xe48`** (OS: `0xe18`) |
| `RING_ENUM_GPC` | `0x5` | `0x5` | **`0x6`** | **`0x6`** |
| `GR_TOPO` | `0x06030005` | `0x06030005` | **`0x06030006`** | **`0x06030006`** |
| `PPRIV_GPC5` | `0xbadf2025` | `0xbadf2025` | **`0x00000000`** | **`0x00000000`** |
| `STAT_TPC0..5` | `[3f,31,31,31,31,32]` | `[30,30,30,30,31,32]` | `[30,30,30,30,31,32]` | `[30,30,30,30,31,32]` |
| `SS0` / `SS1` (2× Tensor) | `0x88888888` / `0x8` | `0x88888888` / `0x8` | `0x0` / `0x0` (reset) | **`0x88888888` / `0x8`** |
| `PDISP` / `INTR` | `0xc5700400` / `0x0` | `0xc5700400` / `0x0` | `0xc5700400` / `0x0` | `0xc5700400` / `0x0` |

### Key Implementation Details (Lessons Learned)
1. **Use exact `cmp_fuse_core` DEF/CP masks:** Reading `TPC_EDIT_DEFECTIVE` and `TPC_EDIT_DISABLE_CP` ensures factory-defective TPCs remain disabled while every healthy `[OFF]` TPC (including all 4 TPCs in `GPC0`) is cleared.
2. **Do not touch PLM-protected `THERM_206F0` manually:** Writing `THERM_206F0` directly triggers `RING_INTR0 = 0x100`. Letting stock VBIOS DevInit re-run across PCIe FLR updates `THERM_206F0` (`0x3e → 0x3f`) and `THERM_206E4` automatically with zero interrupts.
3. **Post-FLR `PGRAPH IN_RESET` (`0xbadf1200`) is expected pre-OS:** Before the OS driver lifts `PGRAPH` out of reset, all 6 `GR_UNIT0..5` read `0xbadf1200` (not `0xbadf2025` unconnected). The success predicate checks `RING_ENUM_GPC == 6`, `GR_TOPO & 0xff == 6`, `PPRIV_GPC5 == 0`, `GR_GPC5_UNIT != 0xbadf2025`, and `PDISP` alive, with fail-closed rollback on any mismatch.
4. **Pass 2 FWSEC + Booter re-ignition:** Because Turing `FEAT_PLM` and `SS0/SS1` selectors reset across FLR, Pass 2 re-arms PCI Bus Master Enable (`cmd 0x0003 → 0x0007`), re-ignites FWSEC/WPR2, re-runs Booter to restore `SS0 = 0x88888888 / SS1 = 0x8`, and completes `NATIVE-GOP` recovery so Windows boots with full display output.

---

## 5. Step-by-Step Reproduction Guide (Build & Usage)

> [!NOTE]
> This repository contains **source code, patches, documentation, and sanitized logs only** — it does **not** redistribute any proprietary NVIDIA firmware binaries. All required Turing firmware files are generated/staged by upstream [`physicsdolphin/nv-uefi-unlocker`](https://github.com/physicsdolphin/nv-uefi-unlocker) (`make-usbroot` with its default Turing `all-gates` `v67-tu10x-four-plm.bin` payload — **no custom `doors328` payload is needed** for the default Two-Pass PCIe FLR path).

### Prerequisites
- **Hardware:** NVIDIA Turing GPU (`TU104`, `TU102`, or `TU106`) with:
  1. A **whole-disabled `GPC0`** (`STATUS_OPT_GPC bit 0 == 1`, checkable beforehand with upstream `ssdiag`).
  2. **PCIe Function-Level Reset capability (`PCIe DEVCAP` bit 28 = `1` / `FLReset+`)** — verify via `lspci -vv` (`FLReset+`) or PCIe config space; `FLReset-` cards (such as server Tesla T10 `10de:1e37`) cannot use the FLR two-pass path, and SBR cannot substitute for FLR.
  - *Automatic per-card safety:* `exp_gpc0.rs` dynamically detects the die (`0x162` TU102 / `0x164` TU104 / `0x166` TU106) and reads your card's own `TPC_EDIT_DEFECTIVE` & `TPC_EDIT_DISABLE_CP` registers so factory-defective `[DEF]` TPCs stay protected automatically.
  - *Fail-closed check:* if `GPC0` is not disabled on your card (e.g., another `GPCn` is disabled instead), the loader safely refuses without modifying any registers. *(Adapting to a different disabled `GPCn` only requires changing the bit mask on `OPT_GPC_DISABLE`/`CTRL_OPT_GPC` and the `OPT_PES_GPCn_DIS` offset in `src/exp_gpc0.rs`.)*
- **Build toolchain:** Git + [Rust](https://rustup.rs/) with the UEFI target:
  ```bash
  rustup target add x86_64-unknown-uefi
  ```
- **FAT32 USB flash drive** (always test on a USB stick first before touching your system ESP).

### Step 1 — Clone Upstream, Apply Patch & Build `BOOTX64.EFI`
```bash
git clone https://github.com/physicsdolphin/nv-uefi-unlocker.git
cd nv-uefi-unlocker
git checkout 2b2b841

# Apply the Two-Pass PCIe FLR GPC0 patch (verified with git apply --check)
git apply /path/to/tu104-gpc0-software-unlock/patches/tu104-gpc0-flr.patch

# Build the UEFI loader using the upstream workspace alias (.cargo/config.toml)
cargo efi-tx
# Equivalent full command:
# cargo build --release -p loader --target x86_64-unknown-uefi --features tx
```
The compiled UEFI binary is output to:
```text
target/x86_64-unknown-uefi/release/loader.efi
```

### Step 2 — Stage the Test USB Stick
1. Follow upstream `nv-uefi-unlocker` (`make-usbroot.ps1` / `make-usbroot.sh` with default `--tu10x-payload all-gates`) to create a standard Turing FAT32 USB stick containing `v67-tu10x-four-plm.bin` and the required FWSEC/Booter images.
2. Copy your newly compiled `target/x86_64-unknown-uefi/release/loader.efi` over `\EFI\BOOT\BOOTX64.EFI` on the USB stick.
3. Copy [`configs/tx-exp-gpc0-flr.txt`](configs/tx-exp-gpc0-flr.txt) to the **root** of the USB stick (`\tx-exp-gpc0-flr.txt`) — the GPC0 experiment is **100% opt-in** and stays completely inert unless this marker file is present.
4. Configure `\tx.ini` based on [`configs/tx.ini.example`](configs/tx.ini.example) (`tpc_unlock = all-off`, `output = verbose`, `i_know_what_i_am_doing = 3`).

Expected USB root layout:
```text
<USB_FAT32_ROOT>/
├── EFI/BOOT/BOOTX64.EFI          # Your built loader.efi from Step 1
├── tx.ini                        # From configs/tx.ini.example
├── tx-exp-gpc0-flr.txt           # Opt-in marker from configs/tx-exp-gpc0-flr.txt
├── v67-tu10x-four-plm.bin        # Upstream default Turing all-gates payload
├── booter_load_tu10x.bin         # Staged by upstream make-usbroot
├── fwimage_tu10x.bin             # Staged by upstream make-usbroot
├── fwsignature_tu10x.bin         # Staged by upstream make-usbroot
├── gsp_boot_tu10x.bin            # Staged by upstream make-usbroot
├── gsp_boot_desc_tu10x.bin       # Staged by upstream make-usbroot
└── sec2_bl_tu10x.bin             # Staged by upstream make-usbroot
```

### Step 3 — Boot & Verify
1. Boot from the USB stick in UEFI mode (disable Fast Boot / Secure Boot if required by your motherboard).
2. Confirm `EXP-GPC0: *** JACKPOT POST-FLR!! 6 GPCs LIVE` in `\loader.log`.
3. In Windows/Linux, verify with upstream `ssdiag` (`verdict = UNLOCKED`, all healthy TPCs `[ON]` on `GPC0..5`), confirm CUDA SM count via `nvidia-smi` / CUDA device query, and stress-test 3D stability with **OCCT 3D Adaptive (Extreme)**.
4. To revert to 100% factory stock at any time: perform a **full cold shutdown (~5 seconds power-off)** and boot normally without the USB stick.

---

## 6. Known Quirks & Hardware Limits

- **Hardware `FLReset+` Required (SBR Cannot Replace FLR):** Follow-up hardware validation by `@physicsdolphin` ([#415](https://github.com/physicsdolphin/nv-uefi-unlocker/issues/415)) confirmed two crucial rules:
  1. **Independent `TU106` confirmation:** On a full-die `TU106` RTX 2070, PCIe FLR preserved `EN_SW_OVERRIDE=1` + fuse shadows cleanly and Pass 2 restored `FEAT_PLM`/`SS0`/`SS1`, confirming the exact mechanism across Turing dies.
  2. **`FLReset-` cards (e.g. Tesla T10 `10DE:1E37`) cannot use whole-GPC FLR, and SBR is not a substitute:** All 4 tested Tesla T10 cards advertise `PCIe DEVCAP = 0x00648de1` (bit 28 = `0`, `FLReset-`), whereas a retail RTX 2080 Ti `TU102` in the same host advertises `0x10008de1` (bit 28 = `1`, `FLReset+`). Testing a parent-port **Secondary Bus Reset (SBR)** on T10 wiped `EN_SW_OVERRIDE=0`, `STAT_GPC=0x1`, and all TPC/PES shadows back to factory instead of preserving them across DevInit.
- **Avoid S3 Sleep with Modified Topology:** Use S4 hibernate or a clean shutdown/restart instead of S3 sleep while running with an unlocked GPC/TPC topology.
- **Card Name & PCI ID Stay `RTX 2060` (`10DE:1E89`):** Because the VBIOS is never modified or flashed, Windows and GPU-Z still display `NVIDIA GeForce RTX 2060` (`90.04.63.00.F7`), while GPU-Z `2.72.0`, `nvapi64.dll`, `nvcuda.dll` (all 44 distinct `%smid` `0..43`), `ssdiag`, DirectX, and 3D benchmarks all natively report and utilize the full **44 SM / 2,816 Unified CUDA / 176 TMUs**.
- **Memory Bus / L2 / ROPs & Hardware BGA Mod Notes:** Retail 6 GB RTX 2060 PCBs physically populate only 6 GDDR6 chips (`192-bit`, 3 FBP controllers); the remaining 2 footprints are empty. Software-only DRAM-less L2/ROP unlocking is blocked by Turing's silicon wiring (no inter-FBP `LTC → FBPA` crossbar and global `NUM_ACTIVE_LTCS` address/ROP/CBC hashing). For hardware modders considering BGA GDDR6 soldering (including **`256-bit / 8 GB`** full-FBP and **`224-bit / 7 GB` `HALF_FBPA`** single-healthy-LTC blueprints + pre-solder defect fuse screening), plus a complete `TU104-150` fixed-function engine audit (`NVDEC1`, `NVENC`, `CE`, `L2 slices`), see **[`docs/tu104-fbp-ltc-rop-nvdec-research.md`](docs/tu104-fbp-ltc-rop-nvdec-research.md)**.
- **VRM & Power Limits:** Unlocking 30 → 44 SM increases power density. On a single 8-pin + PCIe slot card (`225 W` electrical limit), staying around `105%–115%` (`199–218 W`) with proper fan curves and confirming stability in OCCT is recommended over running 225 W continuously.

---

## 7. Repository Contents

- [`docs/tu104-fbp-ltc-rop-nvdec-research.md`](docs/tu104-fbp-ltc-rop-nvdec-research.md) — Verified Turing `TU104` `FBP`/`FBPA`/`ROP_L2`/`HALF_FBPA` fuse map, why DRAM-less L2/ROP fails in software, theoretical BGA GDDR6 soldering (`256-bit` & `224-bit HALF_FBPA`) blueprints, and `NVDEC1` / fixed-function engine audit
- [`patches/tu104-gpc0-flr.patch`](patches/tu104-gpc0-flr.patch) — Clean unified diff against `physicsdolphin/nv-uefi-unlocker@2b2b841` (`loader/src/main.rs`, `loader/src/tx.rs`, `loader/src/exp_gpc0.rs`)
- [`src/exp_gpc0.rs`](src/exp_gpc0.rs) — Standalone source of the volatile Two-Pass PCIe FLR module
- [`configs/tx-exp-gpc0-flr.txt`](configs/tx-exp-gpc0-flr.txt) & [`configs/tx.ini.example`](configs/tx.ini.example) — Sanitized opt-in marker and example configuration
- [`evidence/flr_run3_loader.sanitized.log`](evidence/flr_run3_loader.sanitized.log) — Complete sanitized UEFI boot log of the original PoC 6-GPC Two-Pass FLR run
- [`evidence/rc7_official_loader.sanitized.log`](evidence/rc7_official_loader.sanitized.log) & [`evidence/rc7_official_ssdiag_0.9.14.sanitized.txt`](evidence/rc7_official_ssdiag_0.9.14.sanitized.txt) — Complete sanitized UEFI boot log and Windows `ssdiag 0.9.14` readback from official upstream [`v2.3.0-rc7`](https://github.com/physicsdolphin/nv-uefi-unlocker/releases/tag/v2.3.0-rc7) field validation (`gpc_unlock = all-off` + `tpc_unlock = all-off`, `44 SM / 2,816 CUDA`, `44/44 %smid`, `88.98 TFLOPS` WMMA, `Quadro`, `ReBAR 8 GiB`, `CANARY intact`)
- [`evidence/baseline_stock.json`](evidence/baseline_stock.json), [`evidence/baseline_44sm_unlocked.json`](evidence/baseline_44sm_unlocked.json), [`evidence/baseline_48sm_unlocked.json`](evidence/baseline_48sm_unlocked.json) — CUDA/WMMA/`ssdiag` telemetry snapshots
- [`assets/`](assets/) — Cropped Superposition, OCCT, and GPU-Z verification screenshots

---

## 8. Credits & License

- Built on top of **[`physicsdolphin/nv-uefi-unlocker`](https://github.com/physicsdolphin/nv-uefi-unlocker)** — all upstream UEFI loader infrastructure, Turing FWSEC/Booter ignition, `doors328` PLM unlocking, `cmp_fuse_core`, `tb::flr_phase`, and `NATIVE-GOP` recovery belong to the upstream authors.
- Licensed under the **GNU General Public License v2.0** — see [`LICENSE`](LICENSE).

---

## Related Hardware & Reverse Engineering Projects

| Project | Focus | Verified Result |
| :--- | :--- | :--- |
| **[tu104-gpc0-software-unlock](https://github.com/Tamat21/tu104-gpc0-software-unlock)** | Pure-software volatile whole-GPC0 unlock on NVIDIA Turing `TU104` (Two-Pass PCIe FLR, merged in `nv-uefi-unlocker v2.3.0-rc7`) | RTX 2060: `30 → 44 SM` (`2,816 CUDA`, `+46.7%`), `2× Tensor` |
| **[ga104m-ampere-unlock-research](https://github.com/Tamat21/ga104m-ampere-unlock-research)** | Zero-solder PCH GPIO power-glitch, volatile `46 → 48 SM` unlock & PL3 `GSP FWSEC` PIO execution on Ampere `GA104M` | RTX 3070 Ti Laptop: `DSOV=0`, `48/48 SM` (`6,144 CUDA`), Zero-Code-43 Rust UEFI tool |
| **[nv-ssdiag-analyzer](https://github.com/Tamat21/nv-ssdiag-analyzer)** ([Live App](https://tamat21.github.io/nv-ssdiag-analyzer/)) | 100% client-side `ssdiag.txt` & `loader.log` analyzer, interactive `GPC × TPC` die map, safe `tx.ini` generator & privacy sanitizer | Turing / Ampere / Ada / Blackwell (`684` logs verified) |
| **[nvme-hidden-bottlenecks-unlock](https://github.com/Tamat21/nvme-hidden-bottlenecks-unlock)** ([v1.0.0](https://github.com/Tamat21/nvme-hidden-bottlenecks-unlock/releases)) | Zero-BIOS-flash UEFI PCIe `MPS 128B → 256B` auto-unlocker (Intel/AMD), Win11 native `nvmedisk.sys` & modded Solidigm driver RE audit | `+332 MB/s` Seq Read, `+30–171%` 4K IOPS, `−50%` CPU |
