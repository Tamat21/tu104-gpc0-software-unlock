[English](README.md) | **Русский**

# Первый в мире чисто программный обратимый анлок целиком отключённого `GPC0` на NVIDIA Turing (`TU104`)

[![Принято в апстрим](https://img.shields.io/badge/%D0%90%D0%BF%D1%81%D1%82%D1%80%D0%B8%D0%BC-%D0%92%20v2.3.0--rc7-2ea043?style=flat&logo=github)](https://github.com/physicsdolphin/nv-uefi-unlocker/releases/tag/v2.3.0-rc7)
[![Проверено на железе](https://img.shields.io/badge/%D0%9F%D1%80%D0%BE%D0%B2%D0%B5%D1%80%D0%B5%D0%BD%D0%BE-PR%20%23447%20(30%20%E2%86%92%2044%20SM)-1f6feb?style=flat)](https://github.com/physicsdolphin/nv-uefi-unlocker/pull/447)
[![100% обратимо](https://img.shields.io/badge/%D0%91%D0%B5%D0%B7%D0%BE%D0%BF%D0%B0%D1%81%D0%BD%D0%BE%D1%81%D1%82%D1%8C-100%25%20%D0%BE%D0%B1%D1%80%D0%B0%D1%82%D0%B8%D0%BC%D0%BE%20%7C%20%D0%B1%D0%B5%D0%B7%20OTP%2FVBIOS-0969da?style=flat)](#подтверждённые-результаты-на-реальном-железе)
[![ssdiag workbench](https://img.shields.io/badge/%D0%92%D0%B5%D0%B1--%D0%B0%D0%BD%D0%B0%D0%BB%D0%B8%D0%B7%D0%B0%D1%82%D0%BE%D1%80-ssdiag%20workbench-8957e5?style=flat)](https://tamat21.github.io/nv-ssdiag-analyzer/)
[![Лицензия: GPL-2.0](https://img.shields.io/badge/%D0%9B%D0%B8%D1%86%D0%B5%D0%BD%D0%B7%D0%B8%D1%8F-GPL--2.0-lightgrey?style=flat)](LICENSE)

> **Первый в мире чисто программный, на 100% обратимый (временный, до выключения питания) запуск целиком отключённого графического кластера (`GPC0`) на кремнии NVIDIA Turing** — реализован методом **Two-Pass PCIe FLR** в UEFI, **без прошивки VBIOS, без пайки и без прожига OTP-фьюзов**.
>
> **Принято в апстрим и проверено на железе ([#415](https://github.com/physicsdolphin/nv-uefi-unlocker/issues/415), [`v2.3.0-rc7`](https://github.com/physicsdolphin/nv-uefi-unlocker/releases/tag/v2.3.0-rc7)):** подтверждено автором `@physicsdolphin` как *«первое воскрешение целого GPC на Turing»* (и независимо воспроизведено на контрольной `TU106`), интегрировано в основную ветку [`physicsdolphin/nv-uefi-unlocker`](https://github.com/physicsdolphin/nv-uefi-unlocker) **`v2.3.0-rc7`** в виде универсальных опций **`gpc_unlock = all-off` / `GPCx` + `tpc_unlock = all-off`** для всех **`FLReset+` видеокарт Turing** (**RTX 20 `TU102/TU104/TU106`** и **GTX 16 / T-серия / CMP `TU116/TU117`**), и **полностью подтверждено вживую на официальном билде `rc7`** (`30 → 44 SM`, `6/6 GPC`, `2× Tensor`, `Quadro`, `ReBAR 8 ГБ`, `CANARY intact`, `0` ошибок).

Сделано как чистый опциональный патч поверх [`physicsdolphin/nv-uefi-unlocker`](https://github.com/physicsdolphin/nv-uefi-unlocker). В апстриме `nv-uefi-unlocker` (`v2.3.0-rc5`) ранее считалось, что топологические защёлки целого GPC невозможно обновить из EFI/рантайма; этот метод доказывает, что **перезапись теневых регистров фьюзов на Проходе 1 с последующим чистым PCIe Function-Level Reset (FLR) сохраняет `EN_SW_OVERRIDE=1` и все теневые фьюзы, одновременно заставляя родной VBIOS DevInit заново перечислить полное 6-GPC PRI-кольцо**, после чего Проход 2 заново запускает FWSEC и Booter.

### История исследования

Этот метод — результат **~2 месяцев поэтапного исследования и реверс-инжиниринга**: начиная с ранних живых дампов регистров GPU, VBIOS и прошивок GSP, картирования плоскостей фьюзов floorsweeping Turing (`OPT_*` / `CTRL_OPT_*` / `STATUS_OPT_*`), перечисления PRI-кольца (`RING_ENUM_GPC`, `PPRIV`, `PXBAR`), тепловых таблиц VBIOS DevInit (`THERM_206F0`, `THERM_206E4`) и аппаратных доменов сброса (`PGRAPH` reset, развязанный `SBR`, `SW_RESET` и `PCIe FLR`) — и заканчивая живым прорывом **Two-Pass PCIe FLR** на серийной видеокарте.

### Подтверждённые результаты на реальном железе

Проверено на серийной **Palit GeForce RTX 2060 GamingPro OC 6 ГБ (`TU104-150-A1`, PCI ID `10DE:1E89`)**:
- **Ядра:** `30 SM / 1 920 CUDA / 120 TMU / 30 RT` → **`44 SM / 2 816 CUDA / 176 TMU / 44 RT`** (**`+46.7%` ядер**, больше чем у RTX 2070 SUPER с 40 SM)
- **Активные GPC:** `5/6` (`GPC0` полностью отключён на холодном старте) → **`6/6` живых GPC** (`22/22` здоровых TPC включены; оба заводских дефектных `[DEF]` TPC изолированы и оставлены выключенными)
- **Tensor FP16→FP32 (WMMA):** `29.76 TFLOPS` (сток) / `31.74 TFLOPS` (сток + разгон) → **`77.83 TFLOPS` (`2.62×`)**
- **Unigine Superposition (1080p Medium):** `14 912` (сток) → `17 494` (44 SM на стоковых частотах, `+17.3%`) → **`18 889`** (44 SM + разгон, **`+26.7%` к стоку**, **`+17.7%` к стоку в разгоне**)
- **Стабильность:** **0 ошибок** в **OCCT 3D Adaptive (Extreme)** (`04:27` при `218.5 Вт`) и **0 сбросов `nvlddmkm`**

> [!IMPORTANT]
> **Инварианты безопасности (100% обратимо, без записи в железо):**
> - В `FUSE_WDATA` (`0x2100c`) **никогда не выполняется запись**.
> - `CMD_WRITE` / прожиг OTP-фьюзов **никогда не вызывается**.
> - Флеш-память VBIOS **не модифицируется**.
> - **Полное холодное выключение ПК** (обесточивание на ~5 секунд) полностью сбрасывает `EN_SW_OVERRIDE` и возвращает видеокарту в 100% заводской сток (`30 SM / 1 920 CUDA`).
> - Важно: обычная тёплая перезагрузка сохраняет `EN_SW_OVERRIDE` через FLR/reset; для возврата в сток или смены профиля всегда делайте полное выключение.
> - **Экспериментальный метод / На свой страх и риск:** включение дополнительных SM увеличивает ток через фазы VRM, рассчитанные под стоковый SKU. Всегда сначала тестируйте с USB-флешки до установки на ESP, следите за температурами GPU/VRM и держите безопасный Power Limit.

---

## Поддерживаемые карты и кандидаты

Механизм **Two-Pass PCIe FLR** работает на видеокартах **NVIDIA Turing**, где у карты **целиком отключён графический кластер (`GPC`)** (`STATUS_OPT_GPC != 0`), открыт Row-0/1 re-sense теневых фьюзов **и аппаратно поддерживается PCIe Function-Level Reset (`PCIe DEVCAP` бит 28 = `1` / `FLReset+`)**.

- **Этот репозиторий (`patches/tu104-gpc0-flr.patch`):** оригинальный подтверждённый на железе PoC под `TU104` / `TU102` / `TU106` (`FLReset+`) с отключённым `GPC0`.
- **Основная ветка апстрима ([`nv-uefi-unlocker` #415](https://github.com/physicsdolphin/nv-uefi-unlocker/issues/415), вышло в [`v2.3.0-rc7`](https://github.com/physicsdolphin/nv-uefi-unlocker/releases/tag/v2.3.0-rc7)):** универсальные опции **`gpc_unlock = GPCx`** / **`gpc_unlock = all-off`** под **любой** отключённый `GPCx`, с автоподбором 2/3-битной маски PES, возвратом ReBAR/Quadro и поддержкой **GTX 16 (`TU116`/`TU117`)** (один чистый FLR без Прохода 2).

| Видеокарта / Серия | Кристалл | Статус | Примечание |
| :--- | :---: | :--- | :--- |
| **RTX 2060 6 ГБ (`10DE:1E89`, выкл. `GPC0`)** | `TU104-150` | **Подтверждено вживую** | Проверено на Palit GamingPro OC (`FLReset+`): **`30 → 44 SM`** (`6/6 GPC`, `2 816 CUDA`, `2× Tensor`), `0` ошибок в OCCT |
| **RTX 2060 KO и другие отбраковки RTX 2060 (выкл. `GPCn`, напр. `GPC3`)** | `TU104-150` | **Поддерживается (апстрим `gpc_unlock`)** | Требуется `FLReset+`; в PoC-патче поменять битовую маску + `OPT_PES_GPCn_DIS` в `src/exp_gpc0.rs`; в апстриме любой `GPCx` работает из коробки |
| **RTX 2060 / 2060 SUPER / CMP 40HX (если выкл. целый `GPCn`)** | `TU106` | **Поддерживается (апстрим `gpc_unlock`)** | `die_id = 0x166`; сохранение теневых фьюзов через FLR независимо подтверждено `@physicsdolphin` на полной `TU106` RTX 2070; 3-битная маска PES `0x7` вычисляется в апстриме |
| **Quadro RTX / CMP 50HX / `FLReset+` `TU102` (выкл. целый `GPCn`)** | `TU102` | **Поддерживается при `FLReset+` (апстрим)** | `die_id = 0x162`, маска PES `0x7`; проверьте и `STATUS_OPT_GPC` (`ssdiag`), **и** `PCIe DEVCAP` бит 28 = `1` (`FLReset+`, подтверждено на RTX 2080 Ti `0x10008de1`) |
| **Tesla T10 (`10DE:1E37`, `FLReset-`)** | `TU102` | **Анлок целого GPC через FLR не поддерживается** | Проверено `@physicsdolphin` на 4 картах: `PCIe DEVCAP = 0x00648de1` (бит 28 = `0`, **`FLReset-`**). **SBR не заменяет FLR** — сброс шины SBR стирает `EN_SW_OVERRIDE` и теневые фьюзы обратно к заводским. Обычный `tpc_unlock` в активных GPC работает |
| **GTX 1650 (отбраковка `TU116`), CMP 30HX (если выкл. целый `GPCn`)** | `TU116` | **Поддерживается при `FLReset+` (апстрим)** | Работает через штатный чистый post-Gen3 FLR апстрима (Проход 2 не нужен — у GTX 16 нет тензорного тормоза) |
| **GTX 1630 (`8/16 SM`), GTX 1650, NVIDIA T400 (`6/16 SM`) / T600** | `TU117` | **Поддерживается при `FLReset+` (апстрим)** | Высокий шанс целиком отключённого GPC на младших урезанных `TU117`; один чистый FLR без Прохода 2 |
| **RTX 2070 / 2070 SUPER / 2080 / 2080 Ti / GTX 1650S / 1660 / 1660S (все GPC активны)** | `TU10x` / `TU11x` | **Хватает обычного `tpc_unlock`** | Когда все GPC уже включены (`STATUS_OPT_GPC = 0`) и урезаны только отдельные TPC (`[OFF]`), штатный `nv-uefi-unlocker` (`tpc_unlock = all-off`) открывает их напрямую |
| **RTX 30 (Ampere)** | `GA10x` | **Не поддерживается** | Заблокировано аппаратным битом `SECURE_FUSE_RESENSE_DISABLE (0x821058) = 1`, отключающим Row-0/1 re-sense |
| **RTX 40 (Ada) и RTX 50 (Blackwell)** | `AD10x` / `GB20x` | **Не поддерживается** | Другая архитектура фьюзов; для Ada в апстриме используется отдельный метод `OVR` для `RECONF` TPC |
| **GTX 10 (Pascal) и старше** | `GP10x` | **Не поддерживается** | Нет уязвимого пути Booter/FWSEC PLM (подпись через аппаратный BROM в каждом Falcon и лимит DMA 256 Б) |

---

## Простая шпаргалка: что такое GPC, TPC, SM, CUDA, TMU и ROP

Новички часто путают вычислительные блоки и подсистему памяти, когда смотрят на матрицу `ssdiag` или GPU-Z. Вот как устроен кристалл видеокарты NVIDIA на самом деле:

```text
Кристалл GPU (кремний)
├── Вычислительная часть (то, что возвращает программный анлок)
│   └── GPC (кластер графической обработки — крупный блок на 4–8 TPC)
│       └── TPC (кластер текстурирования — минимальная ячейка в ssdiag, 1 TPC = 2 SM)
│           └── SM (потоковый мультипроцессор — рабочий блок с ядрами внутри)
│               ├── Ядра CUDA (Shaders в GPU-Z): 64/SM на Turing, 128/SM на Ampere/Ada/Blackwell
│               ├── TMU (текстурные блоки): 4/SM (растут вместе с разлоченными SM)
│               ├── RT-ядра (трассировка лучей): 1/SM (растут вместе с SM)
│               └── Tensor-ядра (ИИ / DLSS): 8/SM на Turing, 4/SM на Ampere/Ada (+ 2× темп FP16→FP32)
└── Подсистема памяти (физически привязана к чипам GDDR6 на плате — анлок GPC/TPC её НЕ меняет)
    └── FBP (контроллер памяти — шина GDDR6 + кэш L2 + блоки ROP)
```

| Термин / тег | Что это простым языком |
| :--- | :--- |
| **`GPC`** | Крупный вычислительный кластер кристалла (на `TU104` их `6`). Чтобы разбудить **целиком выключенный GPC** на Turing, нужен Two-Pass PCIe FLR (`gpc_unlock` + `tpc_unlock` в `v2.3.0-rc7+` при наличии `FLReset+`). |
| **`TPC`** | Каждая отдельная ячейка в таблице `ssdiag`. **1 TPC = 2 SM** = **128 ядер CUDA** на Turing (`256 CUDA` на Ampere/Ada/Blackwell). |
| **`SM`** | Базовый вычислительный блок внутри TPC. Ядра CUDA, TMU, RT и Tensor жёстко упакованы внутри SM — включить CUDA-ядра отдельно от их SM/TPC физически нельзя. |
| **`FBP` / `ROP` / `L2` / `VRAM`** | Подсистема памяти и финального вывода пикселей, связанная с распаянными чипами GDDR6. Программный анлок GPC/TPC поднимает `SM / CUDA / TMU / RT / Tensor`, а объём VRAM, шина, L2 и число ROP остаются заводскими. |
| **`[ON]` / `[OFF]` / `[DEF]` / `[REC]`** | **`[ON]`** — работает с завода; **`[OFF]`** — здоровый блок, отключённый ради младшей модели (безопасная цель анлока на Turing); **`[DEF]`** — реальный заводской брак (защищён `all-off`, трогать нельзя); **`[REC]`** — срез `RECONF` на RTX 40 под `--ovr-race`. |

> **Подсказка:** чтобы визуально разобрать свой `ssdiag.txt` или `loader.log`, получить готовый безопасный `tx.ini` и в 1 клик вырезать личные GUID/диски перед публикацией — пользуйтесь локальной веб-утилитой **[`ssdiag workbench`](https://tamat21.github.io/nv-ssdiag-analyzer/)** ([исходники](https://github.com/Tamat21/nv-ssdiag-analyzer), работает 100% в браузере, RU/EN).

---

## 1. Карта кристалла (до и после)

Серийные RTX 2060 `TU104-150-A1` используют урезанный кристалл `TU104` (до 6 GPC × 4 TPC = 24 TPC / 48 SM). На данном экземпляре кластер `GPC0` был целиком отключён фьюзами, по одному здоровому `[OFF]` TPC было отключено в `GPC1..3`, а ещё два TPC имели заводские флаги брака (`[DEF]`):

| Кластер | Сток (30 SM / 5 GPC) | Этап 1: обычный анлок (36 SM / 5 GPC) | **Этап 2: Two-Pass FLR (44 SM / 6 GPC)** |
| :--- | :--- | :--- | :--- |
| **`GPC0`** | `[OFF] [OFF] [OFF] [OFF]` — **0 SM (GPC отключён)** | `[OFF] [OFF] [OFF] [OFF]` — 0 SM (GPC отключён) | **`[ ON] [ ON] [ ON] [ ON]` — 4 TPC / 8 SM (ОЖИЛ!)** |
| **`GPC1`** | `[OFF] [ ON] [ ON] [ ON]` — 3 TPC / 6 SM | `[ ON] [ ON] [ ON] [ ON]` — 4 TPC / 8 SM | **`[ ON] [ ON] [ ON] [ ON]` — 4 TPC / 8 SM** |
| **`GPC2`** | `[OFF] [ ON] [ ON] [ ON]` — 3 TPC / 6 SM | `[ ON] [ ON] [ ON] [ ON]` — 4 TPC / 8 SM | **`[ ON] [ ON] [ ON] [ ON]` — 4 TPC / 8 SM** |
| **`GPC3`** | `[OFF] [ ON] [ ON] [ ON]` — 3 TPC / 6 SM | `[ ON] [ ON] [ ON] [ ON]` — 4 TPC / 8 SM | **`[ ON] [ ON] [ ON] [ ON]` — 4 TPC / 8 SM** |
| **`GPC4`** | `[DEF] [ ON] [ ON] [ ON]` — 3 TPC / 6 SM | `[DEF] [ ON] [ ON] [ ON]` — 3 TPC / 6 SM | **`[DEF] [ ON] [ ON] [ ON]` — 3 TPC / 6 SM** |
| **`GPC5`** | `[ ON] [DEF] [ ON] [ ON]` — 3 TPC / 6 SM | `[ ON] [DEF] [ ON] [ ON]` — 3 TPC / 6 SM | **`[ ON] [DEF] [ ON] [ ON]` — 3 TPC / 6 SM** |
| **Итого** | **15 TPC / 30 SM / 1 920 CUDA** | **18 TPC / 36 SM / 2 304 CUDA** | **22 TPC / 44 SM / 2 816 CUDA (+46.7%)** |

---

## 2. Тесты до и после

**Стенд:** Palit GeForce RTX 2060 GamingPro OC 6 ГБ (`TU104-150-A1`, `10DE:1E89`, Samsung GDDR6 192-бит, VBIOS `90.04.63.00.F7`), Intel Core i3-10105F, 16 ГБ DDR4-2667, ASRock B460M Pro4 (`BAR1 = 8192 MiB`), Windows 11 25H2 (build 26200), драйвер NVIDIA `621.47`.

### Прогресс в вычислениях и 3D

| Конфигурация | Активные SM / CUDA | FP32 Compute | Tensor WMMA (FP16→FP32) | Superposition 1080p Med | Min / Avg / Max FPS | Макс. темп. GPU | Прирост к стоку |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **Сток RTX 2060** (190 Вт) | 30 SM / 1 920 | `7.42 TFLOPS` | `29.76 TFLOPS` | `14 912` | `— / 111.54 / 142.02` | `67 °C` | База |
| **Сток + разгон** (`+120/+1000`, PL 105%) | 30 SM / 1 920 | `7.88 TFLOPS` | `31.74 TFLOPS` | `16 050` | `— / 120.05 / 153.58` | `69 °C` | `+7.6%` |
| **Этап 1 (5 GPC, без разгона)** | 36 SM / 2 304 | `8.45 TFLOPS` | `71.82 TFLOPS` (`2.41×`) | — | — | — | — |
| **Этап 2 (6 GPC `GPC0`, без разгона)** | **44 SM / 2 816** | **`9.82 TFLOPS`** (`+32.3%`) | **`77.83 TFLOPS`** (`2.62×`) | **`17 494`** | `— / 130.85 / 168.68` | `71 °C` | **`+17.3%`** |
| **Этап 2 + разгон** (`+120/+1000`, PL 105% / 199.5 Вт) | **44 SM / 2 816** | — | — | **`18 840`** | `99.83 / 140.91 / 183.75` | `73 °C` | **`+26.3%`** (`+17.4%` к стоку + OC) |
| **Этап 2 + разгон** (`+120/+1000`, PL 115% / 218.5 Вт) | **44 SM / 2 816** | — | — | **`18 889`** | **`108.98`** / `141.28` / `183.97` | `76 °C` | **`+26.7%`** (`+17.7%` к стоку + OC) |

> Расширение Power Limit со `105%` (`199.5 Вт`) до `115%` (`218.5 Вт`) убрало просадки частоты по лимиту мощности в пиковых сценах (ровные `2010 МГц` в Superposition и прирост **Min FPS на `+9.2%`**, с `99.83` до `108.98`).

### Скриншоты бенчмарков и стресс-теста

| Сток 30 SM (`14 912`) | Сток 30 SM + разгон (`16 050`) |
| :---: | :---: |
| ![Stock 30 SM](assets/1_stock_30sm_14912.png) | ![Stock 30 SM OC](assets/2_stock_30sm_oc_16050.png) |

| 44 SM (`GPC0` разлочен, без разгона — `17 494`) | 44 SM + разгон PL 105% (`18 840`) |
| :---: | :---: |
| ![44 SM No OC](assets/3_44sm_17494.png) | ![44 SM OC PL105](assets/4_44sm_oc_18840.png) |

| 44 SM + разгон PL 115% (`18 889`, Min FPS `108.98`) | OCCT 3D Adaptive Extreme (`04:27`, `0` ошибок, PL 115%) |
| :---: | :---: |
| ![44 SM OC PL115](assets/5_44sm_oc_pl115_18889.png) | ![OCCT 44 SM Pass](assets/6_occt_44sm_pl115_pass.png) |

### Подтверждение в GPU-Z и полная сводка по ядрам (`1 920` → `2 304` → `2 816` CUDA)

| Этап 1: обычный анлок TPC (`5/6 GPC`, `GPC0` выкл.) — `36 SM / 2 304 CUDA / 144 TMU` *(сток-частоты)* | **Этап 2: этот метод — Two-Pass FLR (`6/6 GPC`, `GPC0` вкл.) — `44 SM / 2 816 CUDA / 176 TMU`** *(разгон + PL 115%)* |
| :---: | :---: |
| <img src="assets/7_gpuz_36sm_2304_stage1.png" width="330" alt="GPU-Z 2.72.0 Этап 1 обычный анлок 36 SM 2304 Unified 144 TMU без GPC0" /> | <img src="assets/8_gpuz_44sm_2816.png" width="330" alt="GPU-Z 2.72.0 Этап 2 Two-Pass FLR анлок GPC0 44 SM 2816 Unified 176 TMU" /> |

| Блок GPU | Сток RTX 2060 (`TU104-150`, `5/6 GPC`) | Этап 1: обычный анлок (`5/6 GPC`, `GPC0` выкл.) | **Этап 2: Two-Pass FLR `GPC0` (`6/6 GPC`, `GPC0` вкл.)** | Итоговый прирост к стоку |
| :--- | :---: | :---: | :---: | :---: |
| **Активные GPC** | `5 / 6` (`GPC0` выкл.) | `5 / 6` (`GPC0` всё ещё выкл.) | **`6 / 6`** (`RING_ENUM_GPC = 6`, `GR_TOPO = 0x06030006`) | **`+1 GPC`** |
| **TPC / SM** | `15 TPC` / `30 SM` | `18 TPC` / `36 SM` | **`22 TPC` / `44 SM`** (все 44 `%smid` `0..43` проверены) | **`+14 SM` (`+46.7%`)** |
| **CUDA-ядра (GPU-Z Shaders)** | `1 920 Unified` | `2 304 Unified` *(уровень RTX 2070)* | **`2 816 Unified`** *(больше RTX 2070 SUPER с `2 560`)* | **`+896 CUDA` (`+46.7%`)** |
| **TMU (в GPU-Z)** | `120` | `144` | **`176 TMU`** (`340.9 GTexel/s` в разгоне) | **`+56 TMU`** |
| **RT-ядра** | `30` | `36` | **`44 RT`** | **`+14 RT`** |
| **Tensor-ядра** | `240` (`0.5×` скорость) | `288` (`2×` скорость, `71.82 TFLOPS`) | **`352 Tensor`** (**полная `2×` скорость**, `77.83 TFLOPS`) | **`+112` + `2.62×` буст** |
| **ROP / L2 / Память (GPU-Z)** | `48` / `3 МБ` / `6144 МБ 192-бит` | `48` / `3 МБ` / `6144 МБ 192-бит` | `48 ROP` / `3 МБ L2` / `6144 МБ 192-бит` (`ReBAR Enabled`) | Без изменений (3 FBP) |

> **Важные пояснения по скриншотам GPU-Z (чтобы никто не путал):**
> - **Почему в поле `Name` всё равно написано `NVIDIA GeForce RTX 2060` (`Device ID: 10DE 1E89`, `BIOS 90.04.63.00.F7`):** VBIOS и PCI ID вообще не перепрошиваются и не подменяются — анлок на 100% обратимый, поэтому Windows и GPU-Z сохраняют заводское название карты, но при этом честно отображают разблокированные **`2816 Unified`** шейдеров и **`48 / 176`** ROP/TMU.
> - **В чём разница между двумя скринами (`2304` и `2816` Unified):** `2304 Unified / 144 TMU` (`36 SM`) — это **Этап 1**, обычный анлок свободных TPC внутри `GPC1..5` *при выключенном `GPC0`*. **`2816 Unified / 176 TMU` (`44 SM`)** — это **Этап 2**, результат **данного метода Two-Pass PCIe FLR** после пробуждения **`GPC0`** (`+4 TPC / +8 SM / +512 CUDA / +32 TMU` напрямую от `GPC0`, подтверждено и в самом GPU-Z `2.72.0`, и в `nvapi64` / `nvcuda` / `ssdiag`).
> - **Почему память, шина и ROP остались `6144 МБ / 192 бит / 48 ROP`:** на розничной плате 6 ГБ RTX 2060 физически распаяно только 6 чипов GDDR6 (3 контроллера FBP), остальные 2 посадочных места пустые.
> - **Почему на скрине `2816` частоты `1472 / 2000 / 1937 МГц` (`Default: 1365 / 1750 / 1830 МГц`):** на момент скриншота активен повседневный профиль разгона в MSI Afterburner (`+107 МГц` ядро / `+1000 МГц` эфф. память, PL 115%); заводские частоты VBIOS не трогались.

---

## 3. Проверка заводских `[DEF]` TPC (почему 44 SM — физический потолок)

Через тестовую USB-флешку оба заводских `[DEF]` TPC были по очереди временно включены и проверены, чтобы отделить искусственную отбраковку от реального брака кремния:

| Тестовая конфигурация | Включённый `[DEF]` TPC | CUDA FP32 / Tensor (проверка `%smid`) | OCCT 3D Adaptive (Extreme) | Вердикт |
| :--- | :--- | :--- | :--- | :--- |
| **`48 SM` (24 TPC)** | `GPC4.TPC0` + `GPC5.TPC1` | **PASS** (`12.48` / `100.21 TFLOPS`, 48/48 `%smid`, `0` ошибок CUDA) | **КРАШ** через 5–6 с (`11× nvlddmkm #153`) | Нестабильно в 3D |
| **`46 SM` (23 TPC)** | Только `GPC4.TPC0` | — | **КРАШ** через 5 с (`3× nvlddmkm #153`) | **Подтверждён жёсткий 3D-дефект** |
| **`46 SM` (23 TPC)** | Только `GPC5.TPC1` | — | **`5 224` ошибки за 15 с** (без краша) | **Подтверждён дефект 3D/TMU/кэша** |
| **`44 SM` (22 TPC)** | **Ни одного (только `all-off`)** | **PASS** (`9.82` / `77.83 TFLOPS`, 44/44 `%smid`, `0` ошибок) | **PASS (`0` ошибок, `04:27` @ `218.5 Вт`)** | **100% здоровый физический максимум** |

Сырые JSON-снимки замеров лежат в [`evidence/`](evidence/).

---

## 4. Технический разбор: почему работает Two-Pass PCIe FLR

### Почему обычная перезапись фьюзов не может разбудить целиком отключённый `GPC0`
Когда Turing `TU104` стартует с `OPT_GPC_DISABLE = 0x1` (`GPC0` выключен), VBIOS GFW/DevInit инициализирует PRI-кольцо, топологию `PGRAPH`, `PPRIV`, `PXBAR` и тепловые маски `THERM` строго **под 5 GPC**:
- `RING_ENUM_GPC = 5`, `GR_TOPO = 0x06030005`, `THERM_206F0 = 0x3e`, `PPRIV_GPC5 = 0xbadf2025`.
- Простое обнуление `OPT_GPC_DISABLE = 0` и `OPT_PES_GPC0 = 0` в теневых регистрах **после** того, как DevInit уже просканировал PRI-кольцо, оставляет `GPC0` отрезанным от PRI-шины (`0xbadf2025`) — драйвер ОС по-прежнему видит 5 GPC или зависает при обращении.

### Механизм Two-Pass PCIe FLR (`src/exp_gpc0.rs`)
Ключевая архитектурная находка: **чистый PCIe Function-Level Reset (FLR) на Turing `TU104` сохраняет `EN_SW_OVERRIDE = 1` и все перезаписанные теневые фьюзы (`OPT_GPC_DISABLE`, `OPT_PES_GPC0`, `OPT_TPC_GPC0..5`), при этом заставляя родной VBIOS GFW/DevInit запуститься заново с видимыми всеми 6 GPC**:

```mermaid
flowchart TD
    A["Холодный старт (5 GPC / 30 SM):<br/>STAT_GPC=0x1, RING_ENUM_GPC=5"] --> B["Проход 1: штатный nv-uefi-unlocker<br/>Открытие FUSE PLM + Booter"]
    B --> C["Re-sense Row-0/1 + EN_SW_OVERRIDE=1<br/>Запись OPT_GPC=0, OPT_PES_GPC0=0,<br/>Безопасный OPT_TPC0..5 (защита DEF|CP)"]
    C --> D["Чистый PCIe FLR (tb::flr_phase)<br/>Теневые фьюзы ПЕРЕЖИВАЮТ FLR!"]
    D --> E["Штатный VBIOS GFW/DevInit перезапускается в режиме 6 GPC<br/>RING_ENUM_GPC=6, GR_TOPO=0x06030006,<br/>THERM_206F0=0x3f, PPRIV_GPC5=0, INTR=0"]
    E --> F["Проход 2: возврат BME + повторный запуск FWSEC и Booter<br/>Восстановление SS0=0x88888888, SS1=0x8 (2x Tensor)"]
    F --> G["Восстановление NATIVE-GOP + Chainload Windows<br/>44 SM / 2 816 CUDA + 2x Tensor в работе!"]
```

### Подтверждённые переходы регистров (из [`evidence/flr_run3_loader.sanitized.log`](evidence/flr_run3_loader.sanitized.log))

| Регистр / Поле | `PRE` (холодный старт) | `AFTER-FUSE` | `POST-FLR` | `POST-PASS2` (передача в ОС) |
| :--- | :---: | :---: | :---: | :---: |
| `EN_SW_OVERRIDE` | `0x1` | `0x1` | **`0x1` (выжил!)** | `0x1` |
| `STAT_GPC` / `OPT_GPC` | `0x1` / `0x1` | `0x0` / `0x0` | **`0x0` / `0x0`** | `0x0` / `0x0` |
| `STAT_PES0` / `OPT_PES0` | `0x7` / `0x3` | `0x4` / `0x0` | **`0x4` / `0x0`** | `0x4` / `0x0` |
| `PTOP_FS` | `0x3f` | `0x1d` | **`0x1d`** | `0x1d` |
| `THERM_206F0` (маска GPC) | `0x3e` (5 GPC) | `0x3e` | **`0x3f` (6 GPC!)** | **`0x3f`** |
| `THERM_206E4` | `0xc98` | `0xc98` | **`0xe48`** | **`0xe48`** (в ОС: `0xe18`) |
| `RING_ENUM_GPC` | `0x5` | `0x5` | **`0x6`** | **`0x6`** |
| `GR_TOPO` | `0x06030005` | `0x06030005` | **`0x06030006`** | **`0x06030006`** |
| `PPRIV_GPC5` | `0xbadf2025` | `0xbadf2025` | **`0x00000000`** | **`0x00000000`** |
| `STAT_TPC0..5` | `[3f,31,31,31,31,32]` | `[30,30,30,30,31,32]` | `[30,30,30,30,31,32]` | `[30,30,30,30,31,32]` |
| `SS0` / `SS1` (2× Tensor) | `0x88888888` / `0x8` | `0x88888888` / `0x8` | `0x0` / `0x0` (сброс) | **`0x88888888` / `0x8`** |
| `PDISP` / `INTR` | `0xc5700400` / `0x0` | `0xc5700400` / `0x0` | `0xc5700400` / `0x0` | `0xc5700400` / `0x0` |

### Ключевые нюансы реализации
1. **Точные маски DEF/CP из `cmp_fuse_core`:** чтение `TPC_EDIT_DEFECTIVE` и `TPC_EDIT_DISABLE_CP` гарантирует, что заводские бракованные TPC остаются отключёнными, пока все здоровые `[OFF]` TPC (включая все 4 TPC в `GPC0`) разблокируются.
2. **Не трогать защищённый PLM регистр `THERM_206F0` вручную:** прямая запись в `THERM_206F0` вызывает `RING_INTR0 = 0x100`. Перезапуск родного VBIOS DevInit через PCIe FLR сам обновляет `THERM_206F0` (`0x3e → 0x3f`) и `THERM_206E4` без единого прерывания.
3. **`PGRAPH IN_RESET` (`0xbadf1200`) после FLR — норма до загрузки ОС:** до инициализации драйвером все 6 `GR_UNIT0..5` читаются как `0xbadf1200` (а не `0xbadf2025` «отключён»). Проверка успеха смотрит на `RING_ENUM_GPC == 6`, `GR_TOPO & 0xff == 6`, `PPRIV_GPC5 == 0`, `GR_GPC5_UNIT != 0xbadf2025` и живой `PDISP`, с безопасным откатом (fail-closed) при любом расхождении.
4. **Проход 2 (повторный запуск FWSEC + Booter):** так как на Turing `FEAT_PLM` и селекторы `SS0/SS1` сбрасываются при FLR, Проход 2 заново включает PCI Bus Master Enable (`cmd 0x0003 → 0x0007`), перезапускает FWSEC/WPR2, прогоняет Booter для возврата `SS0 = 0x88888888 / SS1 = 0x8` и завершает восстановление `NATIVE-GOP` для штатного вывода изображения в Windows.

---

## 5. Пошаговая инструкция по воспроизведению (сборка и запуск)

> [!NOTE]
> Этот репозиторий содержит **только исходный код, патчи, документацию и очищенные логи** — он **не распространяет** проприетарные бинарные прошивки NVIDIA. Все необходимые файлы прошивок Turing формируются штатными скриптами апстрима [`physicsdolphin/nv-uefi-unlocker`](https://github.com/physicsdolphin/nv-uefi-unlocker) (`make-usbroot` со стандартным Turing `all-gates` payload `v67-tu10x-four-plm.bin` — **кастомный `doors328` для базового Two-Pass PCIe FLR не нужен**).

### Требования
- **Железо:** видеокарта NVIDIA Turing (`TU104`, `TU102` или `TU106`), у которой есть:
  1. **Целиком отключённый `GPC0`** (`STATUS_OPT_GPC бит 0 == 1`, заранее проверяется утилитой `ssdiag` из апстрима).
  2. **Аппаратная поддержка PCIe Function-Level Reset (`PCIe DEVCAP` бит 28 = `1` / `FLReset+`)** — проверяется через `lspci -vv` (`FLReset+`) или config space PCIe; карты с `FLReset-` (например, серверные Tesla T10 `10de:1e37`) не поддерживают двухпроходный FLR, а сброс шины SBR не может заменить FLR.
  - *Автоматическая защита под чужую карту:* `exp_gpc0.rs` сам определяет кристалл (`0x162` TU102 / `0x164` TU104 / `0x166` TU106) и читает индивидуальные регистры `TPC_EDIT_DEFECTIVE` и `TPC_EDIT_DISABLE_CP`, автоматически защищая бракованные `[DEF]` TPC конкретной карты.
  - *Защита от несовпадения:* если на вашей карте отключён не `GPC0` (а, например, другой `GPCn`), загрузчик безопасно откажется без модификации регистров. *(Для адаптации под другой `GPCn` достаточно поменять битовую маску в `OPT_GPC_DISABLE`/`CTRL_OPT_GPC` и смещение `OPT_PES_GPCn_DIS` в `src/exp_gpc0.rs`.)*
- **Инструменты сборки:** Git + [Rust](https://rustup.rs/) с UEFI-таргетом:
  ```bash
  rustup target add x86_64-unknown-uefi
  ```
- **USB-флешка в FAT32** (всегда проверяйте на флешке до переноса на системный ESP).

### Шаг 1 — Клонировать апстрим, применить патч и собрать `BOOTX64.EFI`
```bash
git clone https://github.com/physicsdolphin/nv-uefi-unlocker.git
cd nv-uefi-unlocker
git checkout 2b2b841

# Применить патч Two-Pass PCIe FLR для GPC0 (проверен через git apply --check)
git apply /path/to/tu104-gpc0-software-unlock/patches/tu104-gpc0-flr.patch

# Собрать UEFI-загрузчик через встроенный алиас апстрима (.cargo/config.toml)
cargo efi-tx
# Полный эквивалент команды:
# cargo build --release -p loader --target x86_64-unknown-uefi --features tx
```
Готовый UEFI-бинарник появится по пути:
```text
target/x86_64-unknown-uefi/release/loader.efi
```

### Шаг 2 — Подготовить тестовую USB-флешку
1. По инструкции апстрима `nv-uefi-unlocker` (`make-usbroot.ps1` / `make-usbroot.sh` со стандартным `--tu10x-payload all-gates`) соберите базовую FAT32-флешку Turing с `v67-tu10x-four-plm.bin` и файлами FWSEC/Booter.
2. Замените `\EFI\BOOT\BOOTX64.EFI` на флешке вашим собранным `target/x86_64-unknown-uefi/release/loader.efi`.
3. Скопируйте [`configs/tx-exp-gpc0-flr.txt`](configs/tx-exp-gpc0-flr.txt) в **корень** флешки (`\tx-exp-gpc0-flr.txt`) — эксперимент **на 100% опциональный** и полностью неактивен без этого файла-маркера.
4. Настройте `\tx.ini` по образцу [`configs/tx.ini.example`](configs/tx.ini.example) (`tpc_unlock = all-off`, `output = verbose`, `i_know_what_i_am_doing = 3`).

Ожидаемая структура корня USB-флешки:
```text
<USB_FAT32_ROOT>/
├── EFI/BOOT/BOOTX64.EFI          # Собранный loader.efi из Шага 1
├── tx.ini                        # По образцу configs/tx.ini.example
├── tx-exp-gpc0-flr.txt           # Маркер включения из configs/tx-exp-gpc0-flr.txt
├── v67-tu10x-four-plm.bin        # Штатный Turing all-gates payload из апстрима
├── booter_load_tu10x.bin         # Создаётся штатным make-usbroot
├── fwimage_tu10x.bin             # Создаётся штатным make-usbroot
├── fwsignature_tu10x.bin         # Создаётся штатным make-usbroot
├── gsp_boot_tu10x.bin            # Создаётся штатным make-usbroot
├── gsp_boot_desc_tu10x.bin       # Создаётся штатным make-usbroot
└── sec2_bl_tu10x.bin             # Создаётся штатным make-usbroot
```

### Шаг 3 — Загрузка и проверка
1. Загрузитесь с флешки в режиме UEFI (отключите Fast Boot / Secure Boot, если требует материнская плата).
2. Убедитесь в наличии строки `EXP-GPC0: *** JACKPOT POST-FLR!! 6 GPCs LIVE` в `\loader.log`.
3. В Windows/Linux проверьте результат через `ssdiag` (`verdict = UNLOCKED`, все здоровые TPC `[ON]` на `GPC0..5`), проверьте число SM в CUDA и прогоните 3D-стабильность в **OCCT 3D Adaptive (Extreme)**.
4. Для отката в 100% заводской сток в любой момент: выполните **полное выключение ПК (~5 секунд без питания)** и загрузитесь без флешки.

---

## 6. Известные особенности и аппаратные ограничения

- **Обязателен аппаратный `FLReset+` (SBR не заменяет FLR):** дополнительные испытания на железе от `@physicsdolphin` ([#415](https://github.com/physicsdolphin/nv-uefi-unlocker/issues/415)) подтвердили два важных факта:
  1. **Независимое подтверждение на `TU106`:** на полной `TU106` RTX 2070 PCIe FLR точно так же сохранил `EN_SW_OVERRIDE=1` и теневые фьюзы, а Проход 2 восстановил `FEAT_PLM`/`SS0`/`SS1`, подтвердив работоспособность механики на других кристаллах Turing.
  2. **Карты с `FLReset-` (например, Tesla T10 `10DE:1E37`) не подходят, а SBR не спасает:** на 4 протестированных Tesla T10 в `PCIe DEVCAP = 0x00648de1` бит 28 равен `0` (`FLReset-`), тогда как игровая RTX 2080 Ti `TU102` в том же хосте имеет `0x10008de1` (бит 28 = `1`, `FLReset+`). Попытка заменить FLR на **Secondary Bus Reset (SBR)** родительского порта стёрла `EN_SW_OVERRIDE=0`, `STAT_GPC=0x1` и все теневые настройки TPC/PES обратно к заводским.
- **Не используйте сон S3 с изменённой топологией:** при работе с разлоченными GPC/TPC используйте гибернацию S4 или обычную перезагрузку/выключение вместо сна S3.
- **Название карты и PCI ID остаются `RTX 2060` (`10DE:1E89`):** поскольку VBIOS не прошивается и не модифицируется, Windows и GPU-Z сохраняют название `NVIDIA GeForce RTX 2060` (`90.04.63.00.F7`), но при этом GPU-Z `2.72.0`, `nvapi64.dll`, `nvcuda.dll` (все 44 уникальных `%smid` `0..43`), `ssdiag`, DirectX и 3D-бенчмарки напрямую видят и полностью используют все **44 SM / 2 816 Unified CUDA / 176 TMU**.
- **Шина памяти, L2, ROP и BGA-моддинг:** на серийной плате 6 ГБ RTX 2060 физически распаяно только 6 чипов GDDR6 (`192-бит`, 3 контроллера FBP), 2 посадочных места пустые. Чисто программный анлок L2/ROP без DRAM заблокирован схемой кремния Turing (нет меж-FBP кроссбара `LTC → FBPA` и действует глобальное хэширование `NUM_ACTIVE_LTCS`). Подробный разбор, карта фьюзов `0x21xxx`, теоретические схемы BGA-пайки GDDR6 (**`256-бит / 8 ГБ`** и **`224-бит / 7 ГБ` `HALF_FBPA`** с предварительной проверкой дефектных LTC) и аудит остальных блоков (`NVDEC1`, `NVENC`, `CE`, L2-слайсы) — в **[`docs/tu104-fbp-ltc-rop-nvdec-research.ru.md`](docs/tu104-fbp-ltc-rop-nvdec-research.ru.md)**.
- **VRM и Power Limit:** разблокировка 30 → 44 SM повышает плотность тока. На карте с одним 8-pin + слотом PCIe (потолок `225 Вт`) на каждый день разумно держаться около `105%–115%` (`199–218 Вт`) с контролем температур и проверкой в OCCT вместо постоянной работы в упор `225 Вт`.

---

## 7. Содержимое репозитория

- [`docs/tu104-fbp-ltc-rop-nvdec-research.ru.md`](docs/tu104-fbp-ltc-rop-nvdec-research.ru.md) ([EN](docs/tu104-fbp-ltc-rop-nvdec-research.md)) — Проверенная карта фьюзов `TU104` (`FBP`/`FBPA`/`ROP_L2`/`HALF_FBPA`), почему L2/ROP без DRAM не работают программно, гайд/схемы BGA-моддинга (`256-бит` и `224-бит HALF_FBPA`) и аудит `NVDEC1`
- [`patches/tu104-gpc0-flr.patch`](patches/tu104-gpc0-flr.patch) — Чистый unified-патч поверх `physicsdolphin/nv-uefi-unlocker@2b2b841` (`loader/src/main.rs`, `loader/src/tx.rs`, `loader/src/exp_gpc0.rs`)
- [`src/exp_gpc0.rs`](src/exp_gpc0.rs) — Отдельный исходник модуля обратимого анлока Two-Pass PCIe FLR
- [`configs/tx-exp-gpc0-flr.txt`](configs/tx-exp-gpc0-flr.txt) и [`configs/tx.ini.example`](configs/tx.ini.example) — Очищенный файл-маркер и шаблон конфига
- [`evidence/flr_run3_loader.sanitized.log`](evidence/flr_run3_loader.sanitized.log) — Полный очищенный UEFI-лог оригинального PoC 6-GPC старта через Two-Pass FLR
- [`evidence/rc7_official_loader.sanitized.log`](evidence/rc7_official_loader.sanitized.log) и [`evidence/rc7_official_ssdiag_0.9.14.sanitized.txt`](evidence/rc7_official_ssdiag_0.9.14.sanitized.txt) — Полный очищенный UEFI-лог и вывод `ssdiag 0.9.14` полевого теста официального релиза [`v2.3.0-rc7`](https://github.com/physicsdolphin/nv-uefi-unlocker/releases/tag/v2.3.0-rc7) (`gpc_unlock = all-off` + `tpc_unlock = all-off`, `44 SM / 2 816 CUDA`, `44/44 %smid`, `88.98 TFLOPS` WMMA, `Quadro`, `ReBAR 8 ГБ`, `CANARY intact`)
- [`evidence/baseline_stock.json`](evidence/baseline_stock.json), [`evidence/baseline_44sm_unlocked.json`](evidence/baseline_44sm_unlocked.json), [`evidence/baseline_48sm_unlocked.json`](evidence/baseline_48sm_unlocked.json) — JSON-снимки замеров CUDA / WMMA / `ssdiag`
- [`assets/`](assets/) — Обрезанные скриншоты Superposition, OCCT и GPU-Z

---

## 8. Благодарности и лицензия

- Основано на **[`physicsdolphin/nv-uefi-unlocker`](https://github.com/physicsdolphin/nv-uefi-unlocker)** — вся базовая инфраструктура UEFI-загрузчика, запуск FWSEC/Booter на Turing, открытие PLM, `cmp_fuse_core`, `tb::flr_phase` и восстановление `NATIVE-GOP` принадлежат авторам апстрима.
- Лицензия **GNU General Public License v2.0** — см. [`LICENSE`](LICENSE).

---

## Другие исследования железа и реверс-инжиниринга

| Проект | Суть | Подтверждённый результат |
| :--- | :--- | :--- |
| **[tu104-gpc0-software-unlock](https://github.com/Tamat21/tu104-gpc0-software-unlock)** | Чисто программный волатильный анлок целиком отключённого `GPC0` на Turing `TU104` (Two-Pass PCIe FLR, вошло в `v2.3.0-rc7`) | RTX 2060: `30 → 44 SM` (`2 816 CUDA`, `+46.7%`), `2× Tensor` |
| **[ga104m-ampere-unlock-research](https://github.com/Tamat21/ga104m-ampere-unlock-research)** | Программный PCH GPIO power-glitch без пайки, живой анлок `46 → 48 SM` и PL3 `GSP FWSEC` на Ampere `GA104M` | RTX 3070 Ti Laptop: `DSOV=0`, `48/48 SM` (`6 144 CUDA`), Zero-Code-43 UEFI |
| **[nv-ssdiag-analyzer](https://github.com/Tamat21/nv-ssdiag-analyzer)** ([Открыть](https://tamat21.github.io/nv-ssdiag-analyzer/)) | 100% клиентский анализатор `ssdiag.txt` и `loader.log`, карта `GPC × TPC`, генератор `tx.ini` и очистка приватных данных | Turing / Ampere / Ada / Blackwell (`684` лога проверено) |
| **[nvme-hidden-bottlenecks-unlock](https://github.com/Tamat21/nvme-hidden-bottlenecks-unlock)** ([v1.0.0](https://github.com/Tamat21/nvme-hidden-bottlenecks-unlock/releases)) | Универсальный UEFI-модуль `PCIe MPS 128B → 256B` без прошивки BIOS (Intel/AMD), нативный Win11 `nvmedisk.sys` и RE мод-драйвера Solidigm | `+332 МБ/с` Seq Read, `+30–171%` 4K IOPS, `−50%` CPU |
