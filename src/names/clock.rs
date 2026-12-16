//! **Every clock the upstream bindings name in the system, System-Top-Group and always-on domains.**
//!
//! The `SYS` (system), `STG` (System-Top-Group) and `AON` (always-on) domains number their
//! clocks in the upstream device-tree bindings, `JH7110_SYSCLK_*`, `JH7110_STGCLK_*` and
//! `JH7110_AONCLK_*` (\[clock-ids\]).
//! Each constant is one number of one domain, typed by that domain, so a clock of one domain
//! cannot be handed to another domain's window.
//!
//! The crate documentation's section on the names gives the expansion of each abbreviation.

use crate::*;

// ===== SYSCLK =====

/// **`JH7110_SYSCLK_CPU_ROOT`** \[clock-ids\], **0**: the `SYS` domain's clock 0, at byte offset `0x00`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_CPU_ROOT")]
pub const SYSTEM_CLOCK_CPU_ROOT: ClockId<System> = ClockId::new(0);

/// **`JH7110_SYSCLK_CPU_CORE`** \[clock-ids\], **1**: the `SYS` domain's clock 1, at byte offset `0x04`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_CPU_CORE")]
pub const SYSTEM_CLOCK_CPU_CORE: ClockId<System> = ClockId::new(1);

/// **`JH7110_SYSCLK_CPU_BUS`** \[clock-ids\], **2**: the `SYS` domain's clock 2, at byte offset `0x08`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_CPU_BUS")]
pub const SYSTEM_CLOCK_CPU_BUS: ClockId<System> = ClockId::new(2);

/// **`JH7110_SYSCLK_GPU_ROOT`** \[clock-ids\], **3**: the `SYS` domain's clock 3, at byte offset `0x0c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GPU_ROOT")]
pub const SYSTEM_CLOCK_GPU_ROOT: ClockId<System> = ClockId::new(3);

/// **`JH7110_SYSCLK_PERH_ROOT`** \[clock-ids\], **4**: the `SYS` domain's clock 4, at byte offset `0x10`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_PERH_ROOT")]
pub const SYSTEM_CLOCK_PERIPHERAL_ROOT: ClockId<System> = ClockId::new(4);

/// **`JH7110_SYSCLK_NOCSTG_BUS`** \[clock-ids\], **6**: the `SYS` domain's clock 6, at byte offset `0x18`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_NOCSTG_BUS")]
pub const SYSTEM_CLOCK_NETWORK_ON_CHIP_SYSTEM_TOP_GROUP_BUS: ClockId<System> = ClockId::new(6);

/// **`JH7110_SYSCLK_AHB0`** \[clock-ids\], **9**: the `SYS` domain's clock 9, at byte offset `0x24`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_AHB0")]
pub const SYSTEM_CLOCK_ADVANCED_HIGH_PERFORMANCE_BUS_0: ClockId<System> = ClockId::new(9);

/// **`JH7110_SYSCLK_AHB1`** \[clock-ids\], **10**: the `SYS` domain's clock 10, at byte offset `0x28`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_AHB1")]
pub const SYSTEM_CLOCK_ADVANCED_HIGH_PERFORMANCE_BUS_1: ClockId<System> = ClockId::new(10);

/// **`JH7110_SYSCLK_APB0`** \[clock-ids\], **12**: the `SYS` domain's clock 12, at byte offset `0x30`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_APB0")]
pub const SYSTEM_CLOCK_ADVANCED_PERIPHERAL_BUS_0: ClockId<System> = ClockId::new(12);

/// **`JH7110_SYSCLK_PLL0_DIV2`** \[clock-ids\], **13**: the `SYS` domain's clock 13, at byte offset `0x34`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_PLL0_DIV2")]
pub const SYSTEM_CLOCK_PHASE_LOCKED_LOOP_0_DIVIDE_BY_2: ClockId<System> = ClockId::new(13);

/// **`JH7110_SYSCLK_PLL1_DIV2`** \[clock-ids\], **14**: the `SYS` domain's clock 14, at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_PLL1_DIV2")]
pub const SYSTEM_CLOCK_PHASE_LOCKED_LOOP_1_DIVIDE_BY_2: ClockId<System> = ClockId::new(14);

/// **`JH7110_SYSCLK_PLL2_DIV2`** \[clock-ids\], **15**: the `SYS` domain's clock 15, at byte offset `0x3c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_PLL2_DIV2")]
pub const SYSTEM_CLOCK_PHASE_LOCKED_LOOP_2_DIVIDE_BY_2: ClockId<System> = ClockId::new(15);

/// **`JH7110_SYSCLK_AUDIO_ROOT`** \[clock-ids\], **16**: the `SYS` domain's clock 16, at byte offset `0x40`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_AUDIO_ROOT")]
pub const SYSTEM_CLOCK_AUDIO_ROOT: ClockId<System> = ClockId::new(16);

/// **`JH7110_SYSCLK_MCLK_INNER`** \[clock-ids\], **17**: the `SYS` domain's clock 17, at byte offset `0x44`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_MCLK_INNER")]
pub const SYSTEM_CLOCK_MASTER_CLOCK_INNER: ClockId<System> = ClockId::new(17);

/// **`JH7110_SYSCLK_MCLK`** \[clock-ids\], **18**: the `SYS` domain's clock 18, at byte offset `0x48`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_MCLK")]
pub const SYSTEM_CLOCK_MASTER_CLOCK: ClockId<System> = ClockId::new(18);

/// **`JH7110_SYSCLK_MCLK_OUT`** \[clock-ids\], **19**: the `SYS` domain's clock 19, at byte offset `0x4c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_MCLK_OUT")]
pub const SYSTEM_CLOCK_MASTER_CLOCK_OUT: ClockId<System> = ClockId::new(19);

/// **`JH7110_SYSCLK_ISP_2X`** \[clock-ids\], **20**: the `SYS` domain's clock 20, at byte offset `0x50`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_ISP_2X")]
pub const SYSTEM_CLOCK_IMAGE_SIGNAL_PROCESSOR_2X: ClockId<System> = ClockId::new(20);

/// **`JH7110_SYSCLK_ISP_AXI`** \[clock-ids\], **21**: the `SYS` domain's clock 21, at byte offset `0x54`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_ISP_AXI")]
pub const SYSTEM_CLOCK_IMAGE_SIGNAL_PROCESSOR_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<System> =
    ClockId::new(21);

/// **`JH7110_SYSCLK_GCLK0`** \[clock-ids\], **22**: the `SYS` domain's clock 22, at byte offset `0x58`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GCLK0")]
pub const SYSTEM_CLOCK_GCLK0: ClockId<System> = ClockId::new(22);

/// **`JH7110_SYSCLK_GCLK1`** \[clock-ids\], **23**: the `SYS` domain's clock 23, at byte offset `0x5c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GCLK1")]
pub const SYSTEM_CLOCK_GCLK1: ClockId<System> = ClockId::new(23);

/// **`JH7110_SYSCLK_GCLK2`** \[clock-ids\], **24**: the `SYS` domain's clock 24, at byte offset `0x60`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GCLK2")]
pub const SYSTEM_CLOCK_GCLK2: ClockId<System> = ClockId::new(24);

/// **`JH7110_SYSCLK_CORE`** \[clock-ids\], **25**: the `SYS` domain's clock 25, at byte offset `0x64`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_CORE")]
pub const SYSTEM_CLOCK_CORE: ClockId<System> = ClockId::new(25);

/// **`JH7110_SYSCLK_CORE1`** \[clock-ids\], **26**: the `SYS` domain's clock 26, at byte offset `0x68`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_CORE1")]
pub const SYSTEM_CLOCK_CORE1: ClockId<System> = ClockId::new(26);

/// **`JH7110_SYSCLK_CORE2`** \[clock-ids\], **27**: the `SYS` domain's clock 27, at byte offset `0x6c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_CORE2")]
pub const SYSTEM_CLOCK_CORE2: ClockId<System> = ClockId::new(27);

/// **`JH7110_SYSCLK_CORE3`** \[clock-ids\], **28**: the `SYS` domain's clock 28, at byte offset `0x70`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_CORE3")]
pub const SYSTEM_CLOCK_CORE3: ClockId<System> = ClockId::new(28);

/// **`JH7110_SYSCLK_CORE4`** \[clock-ids\], **29**: the `SYS` domain's clock 29, at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_CORE4")]
pub const SYSTEM_CLOCK_CORE4: ClockId<System> = ClockId::new(29);

/// **`JH7110_SYSCLK_DEBUG`** \[clock-ids\], **30**: the `SYS` domain's clock 30, at byte offset `0x78`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_DEBUG")]
pub const SYSTEM_CLOCK_DEBUG: ClockId<System> = ClockId::new(30);

/// **`JH7110_SYSCLK_RTC_TOGGLE`** \[clock-ids\], **31**: the `SYS` domain's clock 31, at byte offset `0x7c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_RTC_TOGGLE")]
pub const SYSTEM_CLOCK_REAL_TIME_CLOCK_TOGGLE: ClockId<System> = ClockId::new(31);

/// **`JH7110_SYSCLK_TRACE0`** \[clock-ids\], **32**: the `SYS` domain's clock 32, at byte offset `0x80`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_TRACE0")]
pub const SYSTEM_CLOCK_TRACE0: ClockId<System> = ClockId::new(32);

/// **`JH7110_SYSCLK_TRACE1`** \[clock-ids\], **33**: the `SYS` domain's clock 33, at byte offset `0x84`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_TRACE1")]
pub const SYSTEM_CLOCK_TRACE1: ClockId<System> = ClockId::new(33);

/// **`JH7110_SYSCLK_TRACE2`** \[clock-ids\], **34**: the `SYS` domain's clock 34, at byte offset `0x88`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_TRACE2")]
pub const SYSTEM_CLOCK_TRACE2: ClockId<System> = ClockId::new(34);

/// **`JH7110_SYSCLK_TRACE3`** \[clock-ids\], **35**: the `SYS` domain's clock 35, at byte offset `0x8c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_TRACE3")]
pub const SYSTEM_CLOCK_TRACE3: ClockId<System> = ClockId::new(35);

/// **`JH7110_SYSCLK_TRACE4`** \[clock-ids\], **36**: the `SYS` domain's clock 36, at byte offset `0x90`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_TRACE4")]
pub const SYSTEM_CLOCK_TRACE4: ClockId<System> = ClockId::new(36);

/// **`JH7110_SYSCLK_TRACE_COM`** \[clock-ids\], **37**: the `SYS` domain's clock 37, at byte offset `0x94`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_TRACE_COM")]
pub const SYSTEM_CLOCK_TRACE_COM: ClockId<System> = ClockId::new(37);

/// **`JH7110_SYSCLK_NOC_BUS_CPU_AXI`** \[clock-ids\], **38**: the `SYS` domain's clock 38, at byte offset `0x98`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_NOC_BUS_CPU_AXI")]
pub const SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_CPU_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<System> =
    ClockId::new(38);

/// **`JH7110_SYSCLK_NOC_BUS_AXICFG0_AXI`** \[clock-ids\], **39**: the `SYS` domain's clock 39, at byte offset `0x9c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_NOC_BUS_AXICFG0_AXI")]
pub const SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<System> = ClockId::new(39);

/// **`JH7110_SYSCLK_OSC_DIV2`** \[clock-ids\], **40**: the `SYS` domain's clock 40, at byte offset `0xa0`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_OSC_DIV2")]
pub const SYSTEM_CLOCK_OSCILLATOR_DIVIDE_BY_2: ClockId<System> = ClockId::new(40);

/// **`JH7110_SYSCLK_PLL1_DIV4`** \[clock-ids\], **41**: the `SYS` domain's clock 41, at byte offset `0xa4`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_PLL1_DIV4")]
pub const SYSTEM_CLOCK_PHASE_LOCKED_LOOP_1_DIVIDE_BY_4: ClockId<System> = ClockId::new(41);

/// **`JH7110_SYSCLK_PLL1_DIV8`** \[clock-ids\], **42**: the `SYS` domain's clock 42, at byte offset `0xa8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_PLL1_DIV8")]
pub const SYSTEM_CLOCK_PHASE_LOCKED_LOOP_1_DIVIDE_BY_8: ClockId<System> = ClockId::new(42);

/// **`JH7110_SYSCLK_DDR_BUS`** \[clock-ids\], **43**: the `SYS` domain's clock 43, at byte offset `0xac`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_DDR_BUS")]
pub const SYSTEM_CLOCK_DOUBLE_DATA_RATE_BUS: ClockId<System> = ClockId::new(43);

/// **`JH7110_SYSCLK_DDR_AXI`** \[clock-ids\], **44**: the `SYS` domain's clock 44, at byte offset `0xb0`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_DDR_AXI")]
pub const SYSTEM_CLOCK_DOUBLE_DATA_RATE_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<System> =
    ClockId::new(44);

/// **`JH7110_SYSCLK_GPU_CORE`** \[clock-ids\], **45**: the `SYS` domain's clock 45, at byte offset `0xb4`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GPU_CORE")]
pub const SYSTEM_CLOCK_GPU_CORE: ClockId<System> = ClockId::new(45);

/// **`JH7110_SYSCLK_GPU_CORE_CLK`** \[clock-ids\], **46**: the `SYS` domain's clock 46, at byte offset `0xb8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GPU_CORE_CLK")]
pub const SYSTEM_CLOCK_GPU_CORE_CLOCK: ClockId<System> = ClockId::new(46);

/// **`JH7110_SYSCLK_GPU_SYS_CLK`** \[clock-ids\], **47**: the `SYS` domain's clock 47, at byte offset `0xbc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GPU_SYS_CLK")]
pub const SYSTEM_CLOCK_GPU_SYSTEM_CLOCK: ClockId<System> = ClockId::new(47);

/// **`JH7110_SYSCLK_GPU_APB`** \[clock-ids\], **48**: the `SYS` domain's clock 48, at byte offset `0xc0`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GPU_APB")]
pub const SYSTEM_CLOCK_GPU_ADVANCED_PERIPHERAL_BUS: ClockId<System> = ClockId::new(48);

/// **`JH7110_SYSCLK_GPU_RTC_TOGGLE`** \[clock-ids\], **49**: the `SYS` domain's clock 49, at byte offset `0xc4`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GPU_RTC_TOGGLE")]
pub const SYSTEM_CLOCK_GPU_REAL_TIME_CLOCK_TOGGLE: ClockId<System> = ClockId::new(49);

/// **`JH7110_SYSCLK_NOC_BUS_GPU_AXI`** \[clock-ids\], **50**: the `SYS` domain's clock 50, at byte offset `0xc8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_NOC_BUS_GPU_AXI")]
pub const SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_GPU_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<System> =
    ClockId::new(50);

/// **`JH7110_SYSCLK_ISP_TOP_CORE`** \[clock-ids\], **51**: the `SYS` domain's clock 51, at byte offset `0xcc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_ISP_TOP_CORE")]
pub const SYSTEM_CLOCK_IMAGE_SIGNAL_PROCESSOR_TOP_CORE: ClockId<System> = ClockId::new(51);

/// **`JH7110_SYSCLK_ISP_TOP_AXI`** \[clock-ids\], **52**: the `SYS` domain's clock 52, at byte offset `0xd0`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_ISP_TOP_AXI")]
pub const SYSTEM_CLOCK_IMAGE_SIGNAL_PROCESSOR_TOP_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<System> =
    ClockId::new(52);

/// **`JH7110_SYSCLK_NOC_BUS_ISP_AXI`** \[clock-ids\], **53**: the `SYS` domain's clock 53, at byte offset `0xd4`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_NOC_BUS_ISP_AXI")]
pub const SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_IMAGE_SIGNAL_PROCESSOR_ADVANCED_EXTENSIBLE_INTERFACE:
    ClockId<System> = ClockId::new(53);

/// **`JH7110_SYSCLK_HIFI4_CORE`** \[clock-ids\], **54**: the `SYS` domain's clock 54, at byte offset `0xd8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_HIFI4_CORE")]
pub const SYSTEM_CLOCK_HIFI4_DIGITAL_SIGNAL_PROCESSOR_CORE: ClockId<System> = ClockId::new(54);

/// **`JH7110_SYSCLK_HIFI4_AXI`** \[clock-ids\], **55**: the `SYS` domain's clock 55, at byte offset `0xdc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_HIFI4_AXI")]
pub const SYSTEM_CLOCK_HIFI4_DIGITAL_SIGNAL_PROCESSOR_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<
    System,
> = ClockId::new(55);

/// **`JH7110_SYSCLK_AXI_CFG1_MAIN`** \[clock-ids\], **56**: the `SYS` domain's clock 56, at byte offset `0xe0`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_AXI_CFG1_MAIN")]
pub const SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_1_MAIN: ClockId<System> =
    ClockId::new(56);

/// **`JH7110_SYSCLK_AXI_CFG1_AHB`** \[clock-ids\], **57**: the `SYS` domain's clock 57, at byte offset `0xe4`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_AXI_CFG1_AHB")]
pub const SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_1_ADVANCED_HIGH_PERFORMANCE_BUS: ClockId<System> = ClockId::new(57);

/// **`JH7110_SYSCLK_VOUT_SRC`** \[clock-ids\], **58**: the `SYS` domain's clock 58, at byte offset `0xe8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_VOUT_SRC")]
pub const SYSTEM_CLOCK_VIDEO_OUTPUT_SOURCE: ClockId<System> = ClockId::new(58);

/// **`JH7110_SYSCLK_VOUT_AXI`** \[clock-ids\], **59**: the `SYS` domain's clock 59, at byte offset `0xec`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_VOUT_AXI")]
pub const SYSTEM_CLOCK_VIDEO_OUTPUT_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<System> =
    ClockId::new(59);

/// **`JH7110_SYSCLK_NOC_BUS_DISP_AXI`** \[clock-ids\], **60**: the `SYS` domain's clock 60, at byte offset `0xf0`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_NOC_BUS_DISP_AXI")]
pub const SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_DISPLAY_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<System> =
    ClockId::new(60);

/// **`JH7110_SYSCLK_VOUT_TOP_AHB`** \[clock-ids\], **61**: the `SYS` domain's clock 61, at byte offset `0xf4`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_VOUT_TOP_AHB")]
pub const SYSTEM_CLOCK_VIDEO_OUTPUT_TOP_ADVANCED_HIGH_PERFORMANCE_BUS: ClockId<System> =
    ClockId::new(61);

/// **`JH7110_SYSCLK_VOUT_TOP_AXI`** \[clock-ids\], **62**: the `SYS` domain's clock 62, at byte offset `0xf8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_VOUT_TOP_AXI")]
pub const SYSTEM_CLOCK_VIDEO_OUTPUT_TOP_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<System> =
    ClockId::new(62);

/// **`JH7110_SYSCLK_VOUT_TOP_HDMITX0_MCLK`** \[clock-ids\], **63**: the `SYS` domain's clock 63, at byte offset `0xfc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_VOUT_TOP_HDMITX0_MCLK")]
pub const SYSTEM_CLOCK_VIDEO_OUTPUT_TOP_HIGH_DEFINITION_MULTIMEDIA_INTERFACE_TRANSMIT_0_MASTER_CLOCK: ClockId<System> =
    ClockId::new(63);

/// **`JH7110_SYSCLK_VOUT_TOP_MIPIPHY_REF`** \[clock-ids\], **64**: the `SYS` domain's clock 64, at byte offset `0x100`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_VOUT_TOP_MIPIPHY_REF")]
pub const SYSTEM_CLOCK_VIDEO_OUTPUT_TOP_MIPI_PHYSICAL_LAYER_DEVICE_REFERENCE: ClockId<System> =
    ClockId::new(64);

/// **`JH7110_SYSCLK_JPEGC_AXI`** \[clock-ids\], **65**: the `SYS` domain's clock 65, at byte offset `0x104`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_JPEGC_AXI")]
pub const SYSTEM_CLOCK_JPEG_CODEC_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<System> = ClockId::new(65);

/// **`JH7110_SYSCLK_CODAJ12_AXI`** \[clock-ids\], **66**: the `SYS` domain's clock 66, at byte offset `0x108`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_CODAJ12_AXI")]
pub const SYSTEM_CLOCK_CODAJ12_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<System> = ClockId::new(66);

/// **`JH7110_SYSCLK_CODAJ12_CORE`** \[clock-ids\], **67**: the `SYS` domain's clock 67, at byte offset `0x10c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_CODAJ12_CORE")]
pub const SYSTEM_CLOCK_CODAJ12_CORE: ClockId<System> = ClockId::new(67);

/// **`JH7110_SYSCLK_CODAJ12_APB`** \[clock-ids\], **68**: the `SYS` domain's clock 68, at byte offset `0x110`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_CODAJ12_APB")]
pub const SYSTEM_CLOCK_CODAJ12_ADVANCED_PERIPHERAL_BUS: ClockId<System> = ClockId::new(68);

/// **`JH7110_SYSCLK_VDEC_AXI`** \[clock-ids\], **69**: the `SYS` domain's clock 69, at byte offset `0x114`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_VDEC_AXI")]
pub const SYSTEM_CLOCK_VIDEO_DECODER_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<System> =
    ClockId::new(69);

/// **`JH7110_SYSCLK_WAVE511_AXI`** \[clock-ids\], **70**: the `SYS` domain's clock 70, at byte offset `0x118`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_WAVE511_AXI")]
pub const SYSTEM_CLOCK_WAVE511_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<System> = ClockId::new(70);

/// **`JH7110_SYSCLK_WAVE511_BPU`** \[clock-ids\], **71**: the `SYS` domain's clock 71, at byte offset `0x11c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_WAVE511_BPU")]
pub const SYSTEM_CLOCK_WAVE511_BPU: ClockId<System> = ClockId::new(71);

/// **`JH7110_SYSCLK_WAVE511_VCE`** \[clock-ids\], **72**: the `SYS` domain's clock 72, at byte offset `0x120`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_WAVE511_VCE")]
pub const SYSTEM_CLOCK_WAVE511_VCE: ClockId<System> = ClockId::new(72);

/// **`JH7110_SYSCLK_WAVE511_APB`** \[clock-ids\], **73**: the `SYS` domain's clock 73, at byte offset `0x124`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_WAVE511_APB")]
pub const SYSTEM_CLOCK_WAVE511_ADVANCED_PERIPHERAL_BUS: ClockId<System> = ClockId::new(73);

/// **`JH7110_SYSCLK_VDEC_JPG`** \[clock-ids\], **74**: the `SYS` domain's clock 74, at byte offset `0x128`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_VDEC_JPG")]
pub const SYSTEM_CLOCK_VIDEO_DECODER_JPEG: ClockId<System> = ClockId::new(74);

/// **`JH7110_SYSCLK_VDEC_MAIN`** \[clock-ids\], **75**: the `SYS` domain's clock 75, at byte offset `0x12c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_VDEC_MAIN")]
pub const SYSTEM_CLOCK_VIDEO_DECODER_MAIN: ClockId<System> = ClockId::new(75);

/// **`JH7110_SYSCLK_NOC_BUS_VDEC_AXI`** \[clock-ids\], **76**: the `SYS` domain's clock 76, at byte offset `0x130`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_NOC_BUS_VDEC_AXI")]
pub const SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_VIDEO_DECODER_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<
    System,
> = ClockId::new(76);

/// **`JH7110_SYSCLK_VENC_AXI`** \[clock-ids\], **77**: the `SYS` domain's clock 77, at byte offset `0x134`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_VENC_AXI")]
pub const SYSTEM_CLOCK_VIDEO_ENCODER_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<System> =
    ClockId::new(77);

/// **`JH7110_SYSCLK_WAVE420L_AXI`** \[clock-ids\], **78**: the `SYS` domain's clock 78, at byte offset `0x138`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_WAVE420L_AXI")]
pub const SYSTEM_CLOCK_WAVE420L_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<System> = ClockId::new(78);

/// **`JH7110_SYSCLK_WAVE420L_BPU`** \[clock-ids\], **79**: the `SYS` domain's clock 79, at byte offset `0x13c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_WAVE420L_BPU")]
pub const SYSTEM_CLOCK_WAVE420L_BPU: ClockId<System> = ClockId::new(79);

/// **`JH7110_SYSCLK_WAVE420L_VCE`** \[clock-ids\], **80**: the `SYS` domain's clock 80, at byte offset `0x140`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_WAVE420L_VCE")]
pub const SYSTEM_CLOCK_WAVE420L_VCE: ClockId<System> = ClockId::new(80);

/// **`JH7110_SYSCLK_WAVE420L_APB`** \[clock-ids\], **81**: the `SYS` domain's clock 81, at byte offset `0x144`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_WAVE420L_APB")]
pub const SYSTEM_CLOCK_WAVE420L_ADVANCED_PERIPHERAL_BUS: ClockId<System> = ClockId::new(81);

/// **`JH7110_SYSCLK_NOC_BUS_VENC_AXI`** \[clock-ids\], **82**: the `SYS` domain's clock 82, at byte offset `0x148`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_NOC_BUS_VENC_AXI")]
pub const SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_VIDEO_ENCODER_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<
    System,
> = ClockId::new(82);

/// **`JH7110_SYSCLK_AXI_CFG0_MAIN_DIV`** \[clock-ids\], **83**: the `SYS` domain's clock 83, at byte offset `0x14c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_AXI_CFG0_MAIN_DIV")]
pub const SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0_MAIN_DIVIDER: ClockId<System> =
    ClockId::new(83);

/// **`JH7110_SYSCLK_AXI_CFG0_MAIN`** \[clock-ids\], **84**: the `SYS` domain's clock 84, at byte offset `0x150`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_AXI_CFG0_MAIN")]
pub const SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0_MAIN: ClockId<System> =
    ClockId::new(84);

/// **`JH7110_SYSCLK_AXI_CFG0_HIFI4`** \[clock-ids\], **85**: the `SYS` domain's clock 85, at byte offset `0x154`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_AXI_CFG0_HIFI4")]
pub const SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0_HIFI4_DIGITAL_SIGNAL_PROCESSOR: ClockId<System> =
    ClockId::new(85);

/// **`JH7110_SYSCLK_AXIMEM2_AXI`** \[clock-ids\], **86**: the `SYS` domain's clock 86, at byte offset `0x158`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_AXIMEM2_AXI")]
pub const SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_MEMORY_2_ADVANCED_EXTENSIBLE_INTERFACE:
    ClockId<System> = ClockId::new(86);

/// **`JH7110_SYSCLK_QSPI_AHB`** \[clock-ids\], **87**: the `SYS` domain's clock 87, at byte offset `0x15c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_QSPI_AHB")]
pub const SYSTEM_CLOCK_QUEUED_SERIAL_PERIPHERAL_INTERFACE_ADVANCED_HIGH_PERFORMANCE_BUS: ClockId<
    System,
> = ClockId::new(87);

/// **`JH7110_SYSCLK_QSPI_APB`** \[clock-ids\], **88**: the `SYS` domain's clock 88, at byte offset `0x160`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_QSPI_APB")]
pub const SYSTEM_CLOCK_QUEUED_SERIAL_PERIPHERAL_INTERFACE_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(88);

/// **`JH7110_SYSCLK_QSPI_REF_SRC`** \[clock-ids\], **89**: the `SYS` domain's clock 89, at byte offset `0x164`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_QSPI_REF_SRC")]
pub const SYSTEM_CLOCK_QUEUED_SERIAL_PERIPHERAL_INTERFACE_REFERENCE_SOURCE: ClockId<System> =
    ClockId::new(89);

/// **`JH7110_SYSCLK_QSPI_REF`** \[clock-ids\], **90**: the `SYS` domain's clock 90, at byte offset `0x168`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_QSPI_REF")]
pub const SYSTEM_CLOCK_QUEUED_SERIAL_PERIPHERAL_INTERFACE_REFERENCE: ClockId<System> =
    ClockId::new(90);

/// **`JH7110_SYSCLK_USB_125M`** \[clock-ids\], **95**: the `SYS` domain's clock 95, at byte offset `0x17c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_USB_125M")]
pub const SYSTEM_CLOCK_USB_125_MEGAHERTZ: ClockId<System> = ClockId::new(95);

/// **`JH7110_SYSCLK_GMAC1_AHB`** \[clock-ids\], **97**: the `SYS` domain's clock 97, at byte offset `0x184`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GMAC1_AHB")]
pub const SYSTEM_CLOCK_GMAC1_ADVANCED_HIGH_PERFORMANCE_BUS: ClockId<System> = ClockId::new(97);

/// **`JH7110_SYSCLK_GMAC1_AXI`** \[clock-ids\], **98**: the `SYS` domain's clock 98, at byte offset `0x188`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GMAC1_AXI")]
pub const SYSTEM_CLOCK_GMAC1_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<System> = ClockId::new(98);

/// **`JH7110_SYSCLK_GMAC_SRC`** \[clock-ids\], **99**: the `SYS` domain's clock 99, at byte offset `0x18c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GMAC_SRC")]
pub const SYSTEM_CLOCK_GMAC_SOURCE: ClockId<System> = ClockId::new(99);

/// **`JH7110_SYSCLK_GMAC1_GTXCLK`** \[clock-ids\], **100**: the `SYS` domain's clock 100, at byte offset `0x190`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GMAC1_GTXCLK")]
pub const SYSTEM_CLOCK_GMAC1_GIGABIT_TRANSMIT_SOURCE: ClockId<System> = ClockId::new(100);

/// **`JH7110_SYSCLK_GMAC1_RMII_RTX`** \[clock-ids\], **101**: the `SYS` domain's clock 101, at byte offset `0x194`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GMAC1_RMII_RTX")]
pub const SYSTEM_CLOCK_GMAC1_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX: ClockId<System> =
    ClockId::new(101);

/// **`JH7110_SYSCLK_GMAC1_PTP`** \[clock-ids\], **102**: the `SYS` domain's clock 102, at byte offset `0x198`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GMAC1_PTP")]
pub const SYSTEM_CLOCK_GMAC1_PRECISION_TIME_PROTOCOL: ClockId<System> = ClockId::new(102);

/// **`JH7110_SYSCLK_GMAC1_RX`** \[clock-ids\], **103**: the `SYS` domain's clock 103, at byte offset `0x19c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GMAC1_RX")]
pub const SYSTEM_CLOCK_GMAC1_RECEIVE: ClockId<System> = ClockId::new(103);

/// **`JH7110_SYSCLK_GMAC1_RX_INV`** \[clock-ids\], **104**: the `SYS` domain's clock 104, at byte offset `0x1a0`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GMAC1_RX_INV")]
pub const SYSTEM_CLOCK_GMAC1_RECEIVE_INVERTED: ClockId<System> = ClockId::new(104);

/// **`JH7110_SYSCLK_GMAC1_TX`** \[clock-ids\], **105**: the `SYS` domain's clock 105, at byte offset `0x1a4`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GMAC1_TX")]
pub const SYSTEM_CLOCK_GMAC1_TRANSMIT: ClockId<System> = ClockId::new(105);

/// **`JH7110_SYSCLK_GMAC1_TX_INV`** \[clock-ids\], **106**: the `SYS` domain's clock 106, at byte offset `0x1a8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GMAC1_TX_INV")]
pub const SYSTEM_CLOCK_GMAC1_TRANSMIT_INVERTED: ClockId<System> = ClockId::new(106);

/// **`JH7110_SYSCLK_GMAC1_GTXC`** \[clock-ids\], **107**: the `SYS` domain's clock 107, at byte offset `0x1ac`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GMAC1_GTXC")]
pub const SYSTEM_CLOCK_GMAC1_GIGABIT_TRANSMIT: ClockId<System> = ClockId::new(107);

/// **`JH7110_SYSCLK_GMAC_PHY`** \[clock-ids\], **110**: the `SYS` domain's clock 110, at byte offset `0x1b8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_GMAC_PHY")]
pub const SYSTEM_CLOCK_GMAC_PHYSICAL_LAYER_DEVICE: ClockId<System> = ClockId::new(110);

/// **`JH7110_SYSCLK_IOMUX_APB`** \[clock-ids\], **112**: the `SYS` domain's clock 112, at byte offset `0x1c0`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_IOMUX_APB")]
pub const SYSTEM_CLOCK_IO_MULTIPLEXER_ADVANCED_PERIPHERAL_BUS: ClockId<System> = ClockId::new(112);

/// **`JH7110_SYSCLK_MAILBOX_APB`** \[clock-ids\], **113**: the `SYS` domain's clock 113, at byte offset `0x1c4`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_MAILBOX_APB")]
pub const SYSTEM_CLOCK_MAILBOX_ADVANCED_PERIPHERAL_BUS: ClockId<System> = ClockId::new(113);

/// **`JH7110_SYSCLK_INT_CTRL_APB`** \[clock-ids\], **114**: the `SYS` domain's clock 114, at byte offset `0x1c8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_INT_CTRL_APB")]
pub const SYSTEM_CLOCK_INTERRUPT_CONTROLLER_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(114);

/// **`JH7110_SYSCLK_CAN0_APB`** \[clock-ids\], **115**: the `SYS` domain's clock 115, at byte offset `0x1cc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_CAN0_APB")]
pub const SYSTEM_CLOCK_CONTROLLER_AREA_NETWORK_0_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(115);

/// **`JH7110_SYSCLK_CAN0_TIMER`** \[clock-ids\], **116**: the `SYS` domain's clock 116, at byte offset `0x1d0`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_CAN0_TIMER")]
pub const SYSTEM_CLOCK_CONTROLLER_AREA_NETWORK_0_TIMER: ClockId<System> = ClockId::new(116);

/// **`JH7110_SYSCLK_CAN0_CAN`** \[clock-ids\], **117**: the `SYS` domain's clock 117, at byte offset `0x1d4`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_CAN0_CAN")]
pub const SYSTEM_CLOCK_CONTROLLER_AREA_NETWORK_0: ClockId<System> = ClockId::new(117);

/// **`JH7110_SYSCLK_CAN1_APB`** \[clock-ids\], **118**: the `SYS` domain's clock 118, at byte offset `0x1d8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_CAN1_APB")]
pub const SYSTEM_CLOCK_CONTROLLER_AREA_NETWORK_1_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(118);

/// **`JH7110_SYSCLK_CAN1_TIMER`** \[clock-ids\], **119**: the `SYS` domain's clock 119, at byte offset `0x1dc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_CAN1_TIMER")]
pub const SYSTEM_CLOCK_CONTROLLER_AREA_NETWORK_1_TIMER: ClockId<System> = ClockId::new(119);

/// **`JH7110_SYSCLK_CAN1_CAN`** \[clock-ids\], **120**: the `SYS` domain's clock 120, at byte offset `0x1e0`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_CAN1_CAN")]
pub const SYSTEM_CLOCK_CONTROLLER_AREA_NETWORK_1: ClockId<System> = ClockId::new(120);

/// **`JH7110_SYSCLK_PWM_APB`** \[clock-ids\], **121**: the `SYS` domain's clock 121, at byte offset `0x1e4`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_PWM_APB")]
pub const SYSTEM_CLOCK_PULSE_WIDTH_MODULATION_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(121);

/// **`JH7110_SYSCLK_WDT_APB`** \[clock-ids\], **122**: the `SYS` domain's clock 122, at byte offset `0x1e8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_WDT_APB")]
pub const SYSTEM_CLOCK_WATCHDOG_TIMER_ADVANCED_PERIPHERAL_BUS: ClockId<System> = ClockId::new(122);

/// **`JH7110_SYSCLK_WDT_CORE`** \[clock-ids\], **123**: the `SYS` domain's clock 123, at byte offset `0x1ec`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_WDT_CORE")]
pub const SYSTEM_CLOCK_WATCHDOG_TIMER_CORE: ClockId<System> = ClockId::new(123);

/// **`JH7110_SYSCLK_TIMER_APB`** \[clock-ids\], **124**: the `SYS` domain's clock 124, at byte offset `0x1f0`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_TIMER_APB")]
pub const SYSTEM_CLOCK_TIMER_ADVANCED_PERIPHERAL_BUS: ClockId<System> = ClockId::new(124);

/// **`JH7110_SYSCLK_TIMER0`** \[clock-ids\], **125**: the `SYS` domain's clock 125, at byte offset `0x1f4`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_TIMER0")]
pub const SYSTEM_CLOCK_TIMER0: ClockId<System> = ClockId::new(125);

/// **`JH7110_SYSCLK_TIMER1`** \[clock-ids\], **126**: the `SYS` domain's clock 126, at byte offset `0x1f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_TIMER1")]
pub const SYSTEM_CLOCK_TIMER1: ClockId<System> = ClockId::new(126);

/// **`JH7110_SYSCLK_TIMER2`** \[clock-ids\], **127**: the `SYS` domain's clock 127, at byte offset `0x1fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_TIMER2")]
pub const SYSTEM_CLOCK_TIMER2: ClockId<System> = ClockId::new(127);

/// **`JH7110_SYSCLK_TIMER3`** \[clock-ids\], **128**: the `SYS` domain's clock 128, at byte offset `0x200`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_TIMER3")]
pub const SYSTEM_CLOCK_TIMER3: ClockId<System> = ClockId::new(128);

/// **`JH7110_SYSCLK_TEMP_APB`** \[clock-ids\], **129**: the `SYS` domain's clock 129, at byte offset `0x204`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_TEMP_APB")]
pub const SYSTEM_CLOCK_TEMPERATURE_SENSOR_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(129);

/// **`JH7110_SYSCLK_TEMP_CORE`** \[clock-ids\], **130**: the `SYS` domain's clock 130, at byte offset `0x208`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_TEMP_CORE")]
pub const SYSTEM_CLOCK_TEMPERATURE_SENSOR_CORE: ClockId<System> = ClockId::new(130);

/// **`JH7110_SYSCLK_SPI0_APB`** \[clock-ids\], **131**: the `SYS` domain's clock 131, at byte offset `0x20c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_SPI0_APB")]
pub const SYSTEM_CLOCK_SERIAL_PERIPHERAL_INTERFACE_0_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(131);

/// **`JH7110_SYSCLK_SPI1_APB`** \[clock-ids\], **132**: the `SYS` domain's clock 132, at byte offset `0x210`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_SPI1_APB")]
pub const SYSTEM_CLOCK_SERIAL_PERIPHERAL_INTERFACE_1_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(132);

/// **`JH7110_SYSCLK_SPI2_APB`** \[clock-ids\], **133**: the `SYS` domain's clock 133, at byte offset `0x214`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_SPI2_APB")]
pub const SYSTEM_CLOCK_SERIAL_PERIPHERAL_INTERFACE_2_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(133);

/// **`JH7110_SYSCLK_SPI3_APB`** \[clock-ids\], **134**: the `SYS` domain's clock 134, at byte offset `0x218`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_SPI3_APB")]
pub const SYSTEM_CLOCK_SERIAL_PERIPHERAL_INTERFACE_3_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(134);

/// **`JH7110_SYSCLK_SPI4_APB`** \[clock-ids\], **135**: the `SYS` domain's clock 135, at byte offset `0x21c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_SPI4_APB")]
pub const SYSTEM_CLOCK_SERIAL_PERIPHERAL_INTERFACE_4_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(135);

/// **`JH7110_SYSCLK_SPI5_APB`** \[clock-ids\], **136**: the `SYS` domain's clock 136, at byte offset `0x220`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_SPI5_APB")]
pub const SYSTEM_CLOCK_SERIAL_PERIPHERAL_INTERFACE_5_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(136);

/// **`JH7110_SYSCLK_SPI6_APB`** \[clock-ids\], **137**: the `SYS` domain's clock 137, at byte offset `0x224`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_SPI6_APB")]
pub const SYSTEM_CLOCK_SERIAL_PERIPHERAL_INTERFACE_6_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(137);

/// **`JH7110_SYSCLK_I2C0_APB`** \[clock-ids\], **138**: the `SYS` domain's clock 138, at byte offset `0x228`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2C0_APB")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_0_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(138);

/// **`JH7110_SYSCLK_I2C1_APB`** \[clock-ids\], **139**: the `SYS` domain's clock 139, at byte offset `0x22c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2C1_APB")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_1_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(139);

/// **`JH7110_SYSCLK_I2C2_APB`** \[clock-ids\], **140**: the `SYS` domain's clock 140, at byte offset `0x230`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2C2_APB")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_2_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(140);

/// **`JH7110_SYSCLK_I2C3_APB`** \[clock-ids\], **141**: the `SYS` domain's clock 141, at byte offset `0x234`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2C3_APB")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_3_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(141);

/// **`JH7110_SYSCLK_I2C4_APB`** \[clock-ids\], **142**: the `SYS` domain's clock 142, at byte offset `0x238`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2C4_APB")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_4_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(142);

/// **`JH7110_SYSCLK_I2C6_APB`** \[clock-ids\], **144**: the `SYS` domain's clock 144, at byte offset `0x240`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2C6_APB")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_6_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(144);

/// **`JH7110_SYSCLK_UART0_APB`** \[clock-ids\], **145**: the `SYS` domain's clock 145, at byte offset `0x244`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_UART0_APB")]
pub const SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_0_ADVANCED_PERIPHERAL_BUS:
    ClockId<System> = ClockId::new(145);

/// **`JH7110_SYSCLK_UART0_CORE`** \[clock-ids\], **146**: the `SYS` domain's clock 146, at byte offset `0x248`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_UART0_CORE")]
pub const SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_0_CORE: ClockId<System> =
    ClockId::new(146);

/// **`JH7110_SYSCLK_UART1_APB`** \[clock-ids\], **147**: the `SYS` domain's clock 147, at byte offset `0x24c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_UART1_APB")]
pub const SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_1_ADVANCED_PERIPHERAL_BUS:
    ClockId<System> = ClockId::new(147);

/// **`JH7110_SYSCLK_UART1_CORE`** \[clock-ids\], **148**: the `SYS` domain's clock 148, at byte offset `0x250`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_UART1_CORE")]
pub const SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_1_CORE: ClockId<System> =
    ClockId::new(148);

/// **`JH7110_SYSCLK_UART2_APB`** \[clock-ids\], **149**: the `SYS` domain's clock 149, at byte offset `0x254`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_UART2_APB")]
pub const SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_2_ADVANCED_PERIPHERAL_BUS:
    ClockId<System> = ClockId::new(149);

/// **`JH7110_SYSCLK_UART2_CORE`** \[clock-ids\], **150**: the `SYS` domain's clock 150, at byte offset `0x258`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_UART2_CORE")]
pub const SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_2_CORE: ClockId<System> =
    ClockId::new(150);

/// **`JH7110_SYSCLK_UART3_APB`** \[clock-ids\], **151**: the `SYS` domain's clock 151, at byte offset `0x25c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_UART3_APB")]
pub const SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_3_ADVANCED_PERIPHERAL_BUS:
    ClockId<System> = ClockId::new(151);

/// **`JH7110_SYSCLK_UART3_CORE`** \[clock-ids\], **152**: the `SYS` domain's clock 152, at byte offset `0x260`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_UART3_CORE")]
pub const SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_3_CORE: ClockId<System> =
    ClockId::new(152);

/// **`JH7110_SYSCLK_UART4_APB`** \[clock-ids\], **153**: the `SYS` domain's clock 153, at byte offset `0x264`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_UART4_APB")]
pub const SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_4_ADVANCED_PERIPHERAL_BUS:
    ClockId<System> = ClockId::new(153);

/// **`JH7110_SYSCLK_UART4_CORE`** \[clock-ids\], **154**: the `SYS` domain's clock 154, at byte offset `0x268`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_UART4_CORE")]
pub const SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_4_CORE: ClockId<System> =
    ClockId::new(154);

/// **`JH7110_SYSCLK_UART5_APB`** \[clock-ids\], **155**: the `SYS` domain's clock 155, at byte offset `0x26c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_UART5_APB")]
pub const SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_5_ADVANCED_PERIPHERAL_BUS:
    ClockId<System> = ClockId::new(155);

/// **`JH7110_SYSCLK_UART5_CORE`** \[clock-ids\], **156**: the `SYS` domain's clock 156, at byte offset `0x270`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_UART5_CORE")]
pub const SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_5_CORE: ClockId<System> =
    ClockId::new(156);

/// **`JH7110_SYSCLK_PWMDAC_APB`** \[clock-ids\], **157**: the `SYS` domain's clock 157, at byte offset `0x274`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_PWMDAC_APB")]
pub const SYSTEM_CLOCK_PULSE_WIDTH_MODULATION_DIGITAL_TO_ANALOG_CONVERTER_ADVANCED_PERIPHERAL_BUS: ClockId<System> = ClockId::new(157);

/// **`JH7110_SYSCLK_PWMDAC_CORE`** \[clock-ids\], **158**: the `SYS` domain's clock 158, at byte offset `0x278`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_PWMDAC_CORE")]
pub const SYSTEM_CLOCK_PULSE_WIDTH_MODULATION_DIGITAL_TO_ANALOG_CONVERTER_CORE: ClockId<System> =
    ClockId::new(158);

/// **`JH7110_SYSCLK_SPDIF_APB`** \[clock-ids\], **159**: the `SYS` domain's clock 159, at byte offset `0x27c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_SPDIF_APB")]
pub const SYSTEM_CLOCK_SONY_PHILIPS_DIGITAL_INTERFACE_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(159);

/// **`JH7110_SYSCLK_SPDIF_CORE`** \[clock-ids\], **160**: the `SYS` domain's clock 160, at byte offset `0x280`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_SPDIF_CORE")]
pub const SYSTEM_CLOCK_SONY_PHILIPS_DIGITAL_INTERFACE_CORE: ClockId<System> = ClockId::new(160);

/// **`JH7110_SYSCLK_I2STX0_APB`** \[clock-ids\], **161**: the `SYS` domain's clock 161, at byte offset `0x284`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2STX0_APB")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_0_ADVANCED_PERIPHERAL_BUS: ClockId<
    System,
> = ClockId::new(161);

/// **`JH7110_SYSCLK_I2STX0_BCLK_MST`** \[clock-ids\], **162**: the `SYS` domain's clock 162, at byte offset `0x288`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2STX0_BCLK_MST")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_0_BIT_CLOCK_MASTER: ClockId<System> =
    ClockId::new(162);

/// **`JH7110_SYSCLK_I2STX0_BCLK_MST_INV`** \[clock-ids\], **163**: the `SYS` domain's clock 163, at byte offset `0x28c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2STX0_BCLK_MST_INV")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_0_BIT_CLOCK_MASTER_INVERTED:
    ClockId<System> = ClockId::new(163);

/// **`JH7110_SYSCLK_I2STX0_LRCK_MST`** \[clock-ids\], **164**: the `SYS` domain's clock 164, at byte offset `0x290`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2STX0_LRCK_MST")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_0_LEFT_RIGHT_CLOCK_MASTER: ClockId<
    System,
> = ClockId::new(164);

/// **`JH7110_SYSCLK_I2STX0_BCLK`** \[clock-ids\], **165**: the `SYS` domain's clock 165, at byte offset `0x294`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2STX0_BCLK")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_0_BIT_CLOCK: ClockId<System> =
    ClockId::new(165);

/// **`JH7110_SYSCLK_I2STX0_BCLK_INV`** \[clock-ids\], **166**: the `SYS` domain's clock 166, at byte offset `0x298`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2STX0_BCLK_INV")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_0_BIT_CLOCK_INVERTED: ClockId<
    System,
> = ClockId::new(166);

/// **`JH7110_SYSCLK_I2STX0_LRCK`** \[clock-ids\], **167**: the `SYS` domain's clock 167, at byte offset `0x29c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2STX0_LRCK")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_0_LEFT_RIGHT_CLOCK: ClockId<System> =
    ClockId::new(167);

/// **`JH7110_SYSCLK_I2STX1_APB`** \[clock-ids\], **168**: the `SYS` domain's clock 168, at byte offset `0x2a0`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2STX1_APB")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_1_ADVANCED_PERIPHERAL_BUS: ClockId<
    System,
> = ClockId::new(168);

/// **`JH7110_SYSCLK_I2STX1_BCLK_MST`** \[clock-ids\], **169**: the `SYS` domain's clock 169, at byte offset `0x2a4`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2STX1_BCLK_MST")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_1_BIT_CLOCK_MASTER: ClockId<System> =
    ClockId::new(169);

/// **`JH7110_SYSCLK_I2STX1_BCLK_MST_INV`** \[clock-ids\], **170**: the `SYS` domain's clock 170, at byte offset `0x2a8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2STX1_BCLK_MST_INV")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_1_BIT_CLOCK_MASTER_INVERTED:
    ClockId<System> = ClockId::new(170);

/// **`JH7110_SYSCLK_I2STX1_LRCK_MST`** \[clock-ids\], **171**: the `SYS` domain's clock 171, at byte offset `0x2ac`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2STX1_LRCK_MST")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_1_LEFT_RIGHT_CLOCK_MASTER: ClockId<
    System,
> = ClockId::new(171);

/// **`JH7110_SYSCLK_I2STX1_BCLK`** \[clock-ids\], **172**: the `SYS` domain's clock 172, at byte offset `0x2b0`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2STX1_BCLK")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_1_BIT_CLOCK: ClockId<System> =
    ClockId::new(172);

/// **`JH7110_SYSCLK_I2STX1_BCLK_INV`** \[clock-ids\], **173**: the `SYS` domain's clock 173, at byte offset `0x2b4`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2STX1_BCLK_INV")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_1_BIT_CLOCK_INVERTED: ClockId<
    System,
> = ClockId::new(173);

/// **`JH7110_SYSCLK_I2STX1_LRCK`** \[clock-ids\], **174**: the `SYS` domain's clock 174, at byte offset `0x2b8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2STX1_LRCK")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_1_LEFT_RIGHT_CLOCK: ClockId<System> =
    ClockId::new(174);

/// **`JH7110_SYSCLK_I2SRX_APB`** \[clock-ids\], **175**: the `SYS` domain's clock 175, at byte offset `0x2bc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2SRX_APB")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_RECEIVE_ADVANCED_PERIPHERAL_BUS: ClockId<
    System,
> = ClockId::new(175);

/// **`JH7110_SYSCLK_I2SRX_BCLK_MST`** \[clock-ids\], **176**: the `SYS` domain's clock 176, at byte offset `0x2c0`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2SRX_BCLK_MST")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_RECEIVE_BIT_CLOCK_MASTER: ClockId<System> =
    ClockId::new(176);

/// **`JH7110_SYSCLK_I2SRX_BCLK_MST_INV`** \[clock-ids\], **177**: the `SYS` domain's clock 177, at byte offset `0x2c4`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2SRX_BCLK_MST_INV")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_RECEIVE_BIT_CLOCK_MASTER_INVERTED: ClockId<
    System,
> = ClockId::new(177);

/// **`JH7110_SYSCLK_I2SRX_LRCK_MST`** \[clock-ids\], **178**: the `SYS` domain's clock 178, at byte offset `0x2c8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2SRX_LRCK_MST")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_RECEIVE_LEFT_RIGHT_CLOCK_MASTER: ClockId<
    System,
> = ClockId::new(178);

/// **`JH7110_SYSCLK_I2SRX_BCLK`** \[clock-ids\], **179**: the `SYS` domain's clock 179, at byte offset `0x2cc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2SRX_BCLK")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_RECEIVE_BIT_CLOCK: ClockId<System> =
    ClockId::new(179);

/// **`JH7110_SYSCLK_I2SRX_BCLK_INV`** \[clock-ids\], **180**: the `SYS` domain's clock 180, at byte offset `0x2d0`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2SRX_BCLK_INV")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_RECEIVE_BIT_CLOCK_INVERTED: ClockId<System> =
    ClockId::new(180);

/// **`JH7110_SYSCLK_I2SRX_LRCK`** \[clock-ids\], **181**: the `SYS` domain's clock 181, at byte offset `0x2d4`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_I2SRX_LRCK")]
pub const SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_RECEIVE_LEFT_RIGHT_CLOCK: ClockId<System> =
    ClockId::new(181);

/// **`JH7110_SYSCLK_PDM_DMIC`** \[clock-ids\], **182**: the `SYS` domain's clock 182, at byte offset `0x2d8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_PDM_DMIC")]
pub const SYSTEM_CLOCK_PULSE_DENSITY_MODULATION_DIGITAL_MICROPHONE: ClockId<System> =
    ClockId::new(182);

/// **`JH7110_SYSCLK_PDM_APB`** \[clock-ids\], **183**: the `SYS` domain's clock 183, at byte offset `0x2dc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_PDM_APB")]
pub const SYSTEM_CLOCK_PULSE_DENSITY_MODULATION_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(183);

/// **`JH7110_SYSCLK_TDM_AHB`** \[clock-ids\], **184**: the `SYS` domain's clock 184, at byte offset `0x2e0`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_TDM_AHB")]
pub const SYSTEM_CLOCK_TIME_DIVISION_MULTIPLEXING_ADVANCED_HIGH_PERFORMANCE_BUS: ClockId<System> =
    ClockId::new(184);

/// **`JH7110_SYSCLK_TDM_APB`** \[clock-ids\], **185**: the `SYS` domain's clock 185, at byte offset `0x2e4`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_TDM_APB")]
pub const SYSTEM_CLOCK_TIME_DIVISION_MULTIPLEXING_ADVANCED_PERIPHERAL_BUS: ClockId<System> =
    ClockId::new(185);

/// **`JH7110_SYSCLK_TDM_INTERNAL`** \[clock-ids\], **186**: the `SYS` domain's clock 186, at byte offset `0x2e8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_TDM_INTERNAL")]
pub const SYSTEM_CLOCK_TIME_DIVISION_MULTIPLEXING_INTERNAL: ClockId<System> = ClockId::new(186);

/// **`JH7110_SYSCLK_TDM_TDM`** \[clock-ids\], **187**: the `SYS` domain's clock 187, at byte offset `0x2ec`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_TDM_TDM")]
pub const SYSTEM_CLOCK_TIME_DIVISION_MULTIPLEXING: ClockId<System> = ClockId::new(187);

/// **`JH7110_SYSCLK_TDM_TDM_INV`** \[clock-ids\], **188**: the `SYS` domain's clock 188, at byte offset `0x2f0`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_TDM_TDM_INV")]
pub const SYSTEM_CLOCK_TIME_DIVISION_MULTIPLEXING_INVERTED: ClockId<System> = ClockId::new(188);

/// **`JH7110_SYSCLK_JTAG_CERTIFICATION_TRNG`** \[clock-ids\], **189**: the `SYS` domain's clock 189, at byte offset `0x2f4`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSCLK_JTAG_CERTIFICATION_TRNG")]
pub const SYSTEM_CLOCK_JTAG_CERTIFICATION_TRUE_RANDOM_NUMBER_GENERATOR: ClockId<System> =
    ClockId::new(189);

/// Every clock the `SYSCLK` binding names, in binding order, for the test that reads the header.
#[cfg(test)]
pub(crate) const SYSTEM_CLOCKS: &[(&str, ClockId<System>)] = &[
    ("JH7110_SYSCLK_CPU_ROOT", SYSTEM_CLOCK_CPU_ROOT),
    ("JH7110_SYSCLK_CPU_CORE", SYSTEM_CLOCK_CPU_CORE),
    ("JH7110_SYSCLK_CPU_BUS", SYSTEM_CLOCK_CPU_BUS),
    ("JH7110_SYSCLK_GPU_ROOT", SYSTEM_CLOCK_GPU_ROOT),
    ("JH7110_SYSCLK_PERH_ROOT", SYSTEM_CLOCK_PERIPHERAL_ROOT),
    ("JH7110_SYSCLK_BUS_ROOT", SYSTEM_CLOCK_BUS_ROOT),
    ("JH7110_SYSCLK_NOCSTG_BUS", SYSTEM_CLOCK_NETWORK_ON_CHIP_SYSTEM_TOP_GROUP_BUS),
    ("JH7110_SYSCLK_AXI_CFG0", SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0),
    ("JH7110_SYSCLK_STG_AXIAHB", SYSTEM_CLOCK_SYSTEM_TOP_GROUP_ADVANCED_EXTENSIBLE_INTERFACE_ADVANCED_HIGH_PERFORMANCE_BUS),
    ("JH7110_SYSCLK_AHB0", SYSTEM_CLOCK_ADVANCED_HIGH_PERFORMANCE_BUS_0),
    ("JH7110_SYSCLK_AHB1", SYSTEM_CLOCK_ADVANCED_HIGH_PERFORMANCE_BUS_1),
    ("JH7110_SYSCLK_APB_BUS", SYSTEM_CLOCK_ADVANCED_PERIPHERAL_BUS_FUNCTION),
    ("JH7110_SYSCLK_APB0", SYSTEM_CLOCK_ADVANCED_PERIPHERAL_BUS_0),
    ("JH7110_SYSCLK_PLL0_DIV2", SYSTEM_CLOCK_PHASE_LOCKED_LOOP_0_DIVIDE_BY_2),
    ("JH7110_SYSCLK_PLL1_DIV2", SYSTEM_CLOCK_PHASE_LOCKED_LOOP_1_DIVIDE_BY_2),
    ("JH7110_SYSCLK_PLL2_DIV2", SYSTEM_CLOCK_PHASE_LOCKED_LOOP_2_DIVIDE_BY_2),
    ("JH7110_SYSCLK_AUDIO_ROOT", SYSTEM_CLOCK_AUDIO_ROOT),
    ("JH7110_SYSCLK_MCLK_INNER", SYSTEM_CLOCK_MASTER_CLOCK_INNER),
    ("JH7110_SYSCLK_MCLK", SYSTEM_CLOCK_MASTER_CLOCK),
    ("JH7110_SYSCLK_MCLK_OUT", SYSTEM_CLOCK_MASTER_CLOCK_OUT),
    ("JH7110_SYSCLK_ISP_2X", SYSTEM_CLOCK_IMAGE_SIGNAL_PROCESSOR_2X),
    ("JH7110_SYSCLK_ISP_AXI", SYSTEM_CLOCK_IMAGE_SIGNAL_PROCESSOR_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_GCLK0", SYSTEM_CLOCK_GCLK0),
    ("JH7110_SYSCLK_GCLK1", SYSTEM_CLOCK_GCLK1),
    ("JH7110_SYSCLK_GCLK2", SYSTEM_CLOCK_GCLK2),
    ("JH7110_SYSCLK_CORE", SYSTEM_CLOCK_CORE),
    ("JH7110_SYSCLK_CORE1", SYSTEM_CLOCK_CORE1),
    ("JH7110_SYSCLK_CORE2", SYSTEM_CLOCK_CORE2),
    ("JH7110_SYSCLK_CORE3", SYSTEM_CLOCK_CORE3),
    ("JH7110_SYSCLK_CORE4", SYSTEM_CLOCK_CORE4),
    ("JH7110_SYSCLK_DEBUG", SYSTEM_CLOCK_DEBUG),
    ("JH7110_SYSCLK_RTC_TOGGLE", SYSTEM_CLOCK_REAL_TIME_CLOCK_TOGGLE),
    ("JH7110_SYSCLK_TRACE0", SYSTEM_CLOCK_TRACE0),
    ("JH7110_SYSCLK_TRACE1", SYSTEM_CLOCK_TRACE1),
    ("JH7110_SYSCLK_TRACE2", SYSTEM_CLOCK_TRACE2),
    ("JH7110_SYSCLK_TRACE3", SYSTEM_CLOCK_TRACE3),
    ("JH7110_SYSCLK_TRACE4", SYSTEM_CLOCK_TRACE4),
    ("JH7110_SYSCLK_TRACE_COM", SYSTEM_CLOCK_TRACE_COM),
    ("JH7110_SYSCLK_NOC_BUS_CPU_AXI", SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_CPU_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_NOC_BUS_AXICFG0_AXI", SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_OSC_DIV2", SYSTEM_CLOCK_OSCILLATOR_DIVIDE_BY_2),
    ("JH7110_SYSCLK_PLL1_DIV4", SYSTEM_CLOCK_PHASE_LOCKED_LOOP_1_DIVIDE_BY_4),
    ("JH7110_SYSCLK_PLL1_DIV8", SYSTEM_CLOCK_PHASE_LOCKED_LOOP_1_DIVIDE_BY_8),
    ("JH7110_SYSCLK_DDR_BUS", SYSTEM_CLOCK_DOUBLE_DATA_RATE_BUS),
    ("JH7110_SYSCLK_DDR_AXI", SYSTEM_CLOCK_DOUBLE_DATA_RATE_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_GPU_CORE", SYSTEM_CLOCK_GPU_CORE),
    ("JH7110_SYSCLK_GPU_CORE_CLK", SYSTEM_CLOCK_GPU_CORE_CLOCK),
    ("JH7110_SYSCLK_GPU_SYS_CLK", SYSTEM_CLOCK_GPU_SYSTEM_CLOCK),
    ("JH7110_SYSCLK_GPU_APB", SYSTEM_CLOCK_GPU_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_GPU_RTC_TOGGLE", SYSTEM_CLOCK_GPU_REAL_TIME_CLOCK_TOGGLE),
    ("JH7110_SYSCLK_NOC_BUS_GPU_AXI", SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_GPU_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_ISP_TOP_CORE", SYSTEM_CLOCK_IMAGE_SIGNAL_PROCESSOR_TOP_CORE),
    ("JH7110_SYSCLK_ISP_TOP_AXI", SYSTEM_CLOCK_IMAGE_SIGNAL_PROCESSOR_TOP_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_NOC_BUS_ISP_AXI", SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_IMAGE_SIGNAL_PROCESSOR_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_HIFI4_CORE", SYSTEM_CLOCK_HIFI4_DIGITAL_SIGNAL_PROCESSOR_CORE),
    ("JH7110_SYSCLK_HIFI4_AXI", SYSTEM_CLOCK_HIFI4_DIGITAL_SIGNAL_PROCESSOR_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_AXI_CFG1_MAIN", SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_1_MAIN),
    ("JH7110_SYSCLK_AXI_CFG1_AHB", SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_1_ADVANCED_HIGH_PERFORMANCE_BUS),
    ("JH7110_SYSCLK_VOUT_SRC", SYSTEM_CLOCK_VIDEO_OUTPUT_SOURCE),
    ("JH7110_SYSCLK_VOUT_AXI", SYSTEM_CLOCK_VIDEO_OUTPUT_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_NOC_BUS_DISP_AXI", SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_DISPLAY_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_VOUT_TOP_AHB", SYSTEM_CLOCK_VIDEO_OUTPUT_TOP_ADVANCED_HIGH_PERFORMANCE_BUS),
    ("JH7110_SYSCLK_VOUT_TOP_AXI", SYSTEM_CLOCK_VIDEO_OUTPUT_TOP_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_VOUT_TOP_HDMITX0_MCLK", SYSTEM_CLOCK_VIDEO_OUTPUT_TOP_HIGH_DEFINITION_MULTIMEDIA_INTERFACE_TRANSMIT_0_MASTER_CLOCK),
    ("JH7110_SYSCLK_VOUT_TOP_MIPIPHY_REF", SYSTEM_CLOCK_VIDEO_OUTPUT_TOP_MIPI_PHYSICAL_LAYER_DEVICE_REFERENCE),
    ("JH7110_SYSCLK_JPEGC_AXI", SYSTEM_CLOCK_JPEG_CODEC_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_CODAJ12_AXI", SYSTEM_CLOCK_CODAJ12_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_CODAJ12_CORE", SYSTEM_CLOCK_CODAJ12_CORE),
    ("JH7110_SYSCLK_CODAJ12_APB", SYSTEM_CLOCK_CODAJ12_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_VDEC_AXI", SYSTEM_CLOCK_VIDEO_DECODER_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_WAVE511_AXI", SYSTEM_CLOCK_WAVE511_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_WAVE511_BPU", SYSTEM_CLOCK_WAVE511_BPU),
    ("JH7110_SYSCLK_WAVE511_VCE", SYSTEM_CLOCK_WAVE511_VCE),
    ("JH7110_SYSCLK_WAVE511_APB", SYSTEM_CLOCK_WAVE511_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_VDEC_JPG", SYSTEM_CLOCK_VIDEO_DECODER_JPEG),
    ("JH7110_SYSCLK_VDEC_MAIN", SYSTEM_CLOCK_VIDEO_DECODER_MAIN),
    ("JH7110_SYSCLK_NOC_BUS_VDEC_AXI", SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_VIDEO_DECODER_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_VENC_AXI", SYSTEM_CLOCK_VIDEO_ENCODER_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_WAVE420L_AXI", SYSTEM_CLOCK_WAVE420L_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_WAVE420L_BPU", SYSTEM_CLOCK_WAVE420L_BPU),
    ("JH7110_SYSCLK_WAVE420L_VCE", SYSTEM_CLOCK_WAVE420L_VCE),
    ("JH7110_SYSCLK_WAVE420L_APB", SYSTEM_CLOCK_WAVE420L_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_NOC_BUS_VENC_AXI", SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_VIDEO_ENCODER_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_AXI_CFG0_MAIN_DIV", SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0_MAIN_DIVIDER),
    ("JH7110_SYSCLK_AXI_CFG0_MAIN", SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0_MAIN),
    ("JH7110_SYSCLK_AXI_CFG0_HIFI4", SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0_HIFI4_DIGITAL_SIGNAL_PROCESSOR),
    ("JH7110_SYSCLK_AXIMEM2_AXI", SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_MEMORY_2_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_QSPI_AHB", SYSTEM_CLOCK_QUEUED_SERIAL_PERIPHERAL_INTERFACE_ADVANCED_HIGH_PERFORMANCE_BUS),
    ("JH7110_SYSCLK_QSPI_APB", SYSTEM_CLOCK_QUEUED_SERIAL_PERIPHERAL_INTERFACE_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_QSPI_REF_SRC", SYSTEM_CLOCK_QUEUED_SERIAL_PERIPHERAL_INTERFACE_REFERENCE_SOURCE),
    ("JH7110_SYSCLK_QSPI_REF", SYSTEM_CLOCK_QUEUED_SERIAL_PERIPHERAL_INTERFACE_REFERENCE),
    ("JH7110_SYSCLK_SDIO0_AHB", SYSTEM_CLOCK_SD_IO_0_ADVANCED_HIGH_PERFORMANCE_BUS),
    ("JH7110_SYSCLK_SDIO1_AHB", SYSTEM_CLOCK_SD_IO_1_ADVANCED_HIGH_PERFORMANCE_BUS),
    ("JH7110_SYSCLK_SDIO0_SDCARD", SYSTEM_CLOCK_SD_IO_0_SD_CARD),
    ("JH7110_SYSCLK_SDIO1_SDCARD", SYSTEM_CLOCK_SD_IO_1_SD_CARD),
    ("JH7110_SYSCLK_USB_125M", SYSTEM_CLOCK_USB_125_MEGAHERTZ),
    ("JH7110_SYSCLK_NOC_BUS_STG_AXI", SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_SYSTEM_TOP_GROUP_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_GMAC1_AHB", SYSTEM_CLOCK_GMAC1_ADVANCED_HIGH_PERFORMANCE_BUS),
    ("JH7110_SYSCLK_GMAC1_AXI", SYSTEM_CLOCK_GMAC1_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSCLK_GMAC_SRC", SYSTEM_CLOCK_GMAC_SOURCE),
    ("JH7110_SYSCLK_GMAC1_GTXCLK", SYSTEM_CLOCK_GMAC1_GIGABIT_TRANSMIT_SOURCE),
    ("JH7110_SYSCLK_GMAC1_RMII_RTX", SYSTEM_CLOCK_GMAC1_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX),
    ("JH7110_SYSCLK_GMAC1_PTP", SYSTEM_CLOCK_GMAC1_PRECISION_TIME_PROTOCOL),
    ("JH7110_SYSCLK_GMAC1_RX", SYSTEM_CLOCK_GMAC1_RECEIVE),
    ("JH7110_SYSCLK_GMAC1_RX_INV", SYSTEM_CLOCK_GMAC1_RECEIVE_INVERTED),
    ("JH7110_SYSCLK_GMAC1_TX", SYSTEM_CLOCK_GMAC1_TRANSMIT),
    ("JH7110_SYSCLK_GMAC1_TX_INV", SYSTEM_CLOCK_GMAC1_TRANSMIT_INVERTED),
    ("JH7110_SYSCLK_GMAC1_GTXC", SYSTEM_CLOCK_GMAC1_GIGABIT_TRANSMIT),
    ("JH7110_SYSCLK_GMAC0_GTXCLK", SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT_SOURCE),
    ("JH7110_SYSCLK_GMAC0_PTP", SYSTEM_CLOCK_GMAC0_PRECISION_TIME_PROTOCOL),
    ("JH7110_SYSCLK_GMAC_PHY", SYSTEM_CLOCK_GMAC_PHYSICAL_LAYER_DEVICE),
    ("JH7110_SYSCLK_GMAC0_GTXC", SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT),
    ("JH7110_SYSCLK_IOMUX_APB", SYSTEM_CLOCK_IO_MULTIPLEXER_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_MAILBOX_APB", SYSTEM_CLOCK_MAILBOX_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_INT_CTRL_APB", SYSTEM_CLOCK_INTERRUPT_CONTROLLER_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_CAN0_APB", SYSTEM_CLOCK_CONTROLLER_AREA_NETWORK_0_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_CAN0_TIMER", SYSTEM_CLOCK_CONTROLLER_AREA_NETWORK_0_TIMER),
    ("JH7110_SYSCLK_CAN0_CAN", SYSTEM_CLOCK_CONTROLLER_AREA_NETWORK_0),
    ("JH7110_SYSCLK_CAN1_APB", SYSTEM_CLOCK_CONTROLLER_AREA_NETWORK_1_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_CAN1_TIMER", SYSTEM_CLOCK_CONTROLLER_AREA_NETWORK_1_TIMER),
    ("JH7110_SYSCLK_CAN1_CAN", SYSTEM_CLOCK_CONTROLLER_AREA_NETWORK_1),
    ("JH7110_SYSCLK_PWM_APB", SYSTEM_CLOCK_PULSE_WIDTH_MODULATION_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_WDT_APB", SYSTEM_CLOCK_WATCHDOG_TIMER_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_WDT_CORE", SYSTEM_CLOCK_WATCHDOG_TIMER_CORE),
    ("JH7110_SYSCLK_TIMER_APB", SYSTEM_CLOCK_TIMER_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_TIMER0", SYSTEM_CLOCK_TIMER0),
    ("JH7110_SYSCLK_TIMER1", SYSTEM_CLOCK_TIMER1),
    ("JH7110_SYSCLK_TIMER2", SYSTEM_CLOCK_TIMER2),
    ("JH7110_SYSCLK_TIMER3", SYSTEM_CLOCK_TIMER3),
    ("JH7110_SYSCLK_TEMP_APB", SYSTEM_CLOCK_TEMPERATURE_SENSOR_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_TEMP_CORE", SYSTEM_CLOCK_TEMPERATURE_SENSOR_CORE),
    ("JH7110_SYSCLK_SPI0_APB", SYSTEM_CLOCK_SERIAL_PERIPHERAL_INTERFACE_0_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_SPI1_APB", SYSTEM_CLOCK_SERIAL_PERIPHERAL_INTERFACE_1_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_SPI2_APB", SYSTEM_CLOCK_SERIAL_PERIPHERAL_INTERFACE_2_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_SPI3_APB", SYSTEM_CLOCK_SERIAL_PERIPHERAL_INTERFACE_3_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_SPI4_APB", SYSTEM_CLOCK_SERIAL_PERIPHERAL_INTERFACE_4_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_SPI5_APB", SYSTEM_CLOCK_SERIAL_PERIPHERAL_INTERFACE_5_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_SPI6_APB", SYSTEM_CLOCK_SERIAL_PERIPHERAL_INTERFACE_6_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_I2C0_APB", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_0_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_I2C1_APB", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_1_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_I2C2_APB", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_2_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_I2C3_APB", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_3_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_I2C4_APB", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_4_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_I2C5_APB", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_5_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_I2C6_APB", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_6_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_UART0_APB", SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_0_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_UART0_CORE", SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_0_CORE),
    ("JH7110_SYSCLK_UART1_APB", SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_1_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_UART1_CORE", SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_1_CORE),
    ("JH7110_SYSCLK_UART2_APB", SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_2_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_UART2_CORE", SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_2_CORE),
    ("JH7110_SYSCLK_UART3_APB", SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_3_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_UART3_CORE", SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_3_CORE),
    ("JH7110_SYSCLK_UART4_APB", SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_4_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_UART4_CORE", SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_4_CORE),
    ("JH7110_SYSCLK_UART5_APB", SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_5_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_UART5_CORE", SYSTEM_CLOCK_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_5_CORE),
    ("JH7110_SYSCLK_PWMDAC_APB", SYSTEM_CLOCK_PULSE_WIDTH_MODULATION_DIGITAL_TO_ANALOG_CONVERTER_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_PWMDAC_CORE", SYSTEM_CLOCK_PULSE_WIDTH_MODULATION_DIGITAL_TO_ANALOG_CONVERTER_CORE),
    ("JH7110_SYSCLK_SPDIF_APB", SYSTEM_CLOCK_SONY_PHILIPS_DIGITAL_INTERFACE_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_SPDIF_CORE", SYSTEM_CLOCK_SONY_PHILIPS_DIGITAL_INTERFACE_CORE),
    ("JH7110_SYSCLK_I2STX0_APB", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_0_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_I2STX0_BCLK_MST", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_0_BIT_CLOCK_MASTER),
    ("JH7110_SYSCLK_I2STX0_BCLK_MST_INV", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_0_BIT_CLOCK_MASTER_INVERTED),
    ("JH7110_SYSCLK_I2STX0_LRCK_MST", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_0_LEFT_RIGHT_CLOCK_MASTER),
    ("JH7110_SYSCLK_I2STX0_BCLK", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_0_BIT_CLOCK),
    ("JH7110_SYSCLK_I2STX0_BCLK_INV", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_0_BIT_CLOCK_INVERTED),
    ("JH7110_SYSCLK_I2STX0_LRCK", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_0_LEFT_RIGHT_CLOCK),
    ("JH7110_SYSCLK_I2STX1_APB", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_1_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_I2STX1_BCLK_MST", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_1_BIT_CLOCK_MASTER),
    ("JH7110_SYSCLK_I2STX1_BCLK_MST_INV", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_1_BIT_CLOCK_MASTER_INVERTED),
    ("JH7110_SYSCLK_I2STX1_LRCK_MST", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_1_LEFT_RIGHT_CLOCK_MASTER),
    ("JH7110_SYSCLK_I2STX1_BCLK", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_1_BIT_CLOCK),
    ("JH7110_SYSCLK_I2STX1_BCLK_INV", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_1_BIT_CLOCK_INVERTED),
    ("JH7110_SYSCLK_I2STX1_LRCK", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_1_LEFT_RIGHT_CLOCK),
    ("JH7110_SYSCLK_I2SRX_APB", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_RECEIVE_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_I2SRX_BCLK_MST", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_RECEIVE_BIT_CLOCK_MASTER),
    ("JH7110_SYSCLK_I2SRX_BCLK_MST_INV", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_RECEIVE_BIT_CLOCK_MASTER_INVERTED),
    ("JH7110_SYSCLK_I2SRX_LRCK_MST", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_RECEIVE_LEFT_RIGHT_CLOCK_MASTER),
    ("JH7110_SYSCLK_I2SRX_BCLK", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_RECEIVE_BIT_CLOCK),
    ("JH7110_SYSCLK_I2SRX_BCLK_INV", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_RECEIVE_BIT_CLOCK_INVERTED),
    ("JH7110_SYSCLK_I2SRX_LRCK", SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_SOUND_RECEIVE_LEFT_RIGHT_CLOCK),
    ("JH7110_SYSCLK_PDM_DMIC", SYSTEM_CLOCK_PULSE_DENSITY_MODULATION_DIGITAL_MICROPHONE),
    ("JH7110_SYSCLK_PDM_APB", SYSTEM_CLOCK_PULSE_DENSITY_MODULATION_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_TDM_AHB", SYSTEM_CLOCK_TIME_DIVISION_MULTIPLEXING_ADVANCED_HIGH_PERFORMANCE_BUS),
    ("JH7110_SYSCLK_TDM_APB", SYSTEM_CLOCK_TIME_DIVISION_MULTIPLEXING_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSCLK_TDM_INTERNAL", SYSTEM_CLOCK_TIME_DIVISION_MULTIPLEXING_INTERNAL),
    ("JH7110_SYSCLK_TDM_TDM", SYSTEM_CLOCK_TIME_DIVISION_MULTIPLEXING),
    ("JH7110_SYSCLK_TDM_TDM_INV", SYSTEM_CLOCK_TIME_DIVISION_MULTIPLEXING_INVERTED),
    ("JH7110_SYSCLK_JTAG_CERTIFICATION_TRNG", SYSTEM_CLOCK_JTAG_CERTIFICATION_TRUE_RANDOM_NUMBER_GENERATOR),
];

// ===== STGCLK =====

/// **`JH7110_STGCLK_HIFI4_CLK_CORE`** \[clock-ids\], **0**: the `STG` domain's clock 0, at byte offset `0x00`.
/// The Cadence Tensilica `HiFi` 4 digital signal processor (DSP) core clock.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_HIFI4_CLK_CORE")]
pub const SYSTEM_TOP_GROUP_CLOCK_HIFI4_DIGITAL_SIGNAL_PROCESSOR_CLOCK_CORE: ClockId<
    SystemTopGroup,
> = ClockId::new(0);

/// **`JH7110_STGCLK_USB0_APB`** \[clock-ids\], **1**: the `STG` domain's clock 1, at byte offset `0x04`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_USB0_APB")]
pub const SYSTEM_TOP_GROUP_CLOCK_USB_0_ADVANCED_PERIPHERAL_BUS: ClockId<SystemTopGroup> =
    ClockId::new(1);

/// **`JH7110_STGCLK_USB0_UTMI_APB`** \[clock-ids\], **2**: the `STG` domain's clock 2, at byte offset `0x08`.
/// The Universal Serial Bus (USB) 2.0 Transceiver Macrocell Interface clock; the repeated `USB` drops under the `USB_0` prefix.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_USB0_UTMI_APB")]
pub const SYSTEM_TOP_GROUP_CLOCK_USB_0_TRANSCEIVER_MACROCELL_INTERFACE_ADVANCED_PERIPHERAL_BUS:
    ClockId<SystemTopGroup> = ClockId::new(2);

/// **`JH7110_STGCLK_USB0_AXI`** \[clock-ids\], **3**: the `STG` domain's clock 3, at byte offset `0x0c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_USB0_AXI")]
pub const SYSTEM_TOP_GROUP_CLOCK_USB_0_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<SystemTopGroup> =
    ClockId::new(3);

/// **`JH7110_STGCLK_USB0_LPM`** \[clock-ids\], **4**: the `STG` domain's clock 4, at byte offset `0x10`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_USB0_LPM")]
pub const SYSTEM_TOP_GROUP_CLOCK_USB_0_LINK_POWER_MANAGEMENT: ClockId<SystemTopGroup> =
    ClockId::new(4);

/// **`JH7110_STGCLK_USB0_STB`** \[clock-ids\], **5**: the `STG` domain's clock 5, at byte offset `0x14`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_USB0_STB")]
pub const SYSTEM_TOP_GROUP_CLOCK_USB_0_STANDBY: ClockId<SystemTopGroup> = ClockId::new(5);

/// **`JH7110_STGCLK_USB0_APP_125`** \[clock-ids\], **6**: the `STG` domain's clock 6, at byte offset `0x18`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_USB0_APP_125")]
pub const SYSTEM_TOP_GROUP_CLOCK_USB_0_APPLICATION_125_MEGAHERTZ: ClockId<SystemTopGroup> =
    ClockId::new(6);

/// **`JH7110_STGCLK_USB0_REFCLK`** \[clock-ids\], **7**: the `STG` domain's clock 7, at byte offset `0x1c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_USB0_REFCLK")]
pub const SYSTEM_TOP_GROUP_CLOCK_USB_0_REFERENCE_CLOCK: ClockId<SystemTopGroup> = ClockId::new(7);

/// **`JH7110_STGCLK_PCIE0_AXI_MST0`** \[clock-ids\], **8**: the `STG` domain's clock 8, at byte offset `0x20`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_PCIE0_AXI_MST0")]
pub const SYSTEM_TOP_GROUP_CLOCK_PCI_EXPRESS_0_ADVANCED_EXTENSIBLE_INTERFACE_MANAGER_0: ClockId<
    SystemTopGroup,
> = ClockId::new(8);

/// **`JH7110_STGCLK_PCIE0_APB`** \[clock-ids\], **9**: the `STG` domain's clock 9, at byte offset `0x24`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_PCIE0_APB")]
pub const SYSTEM_TOP_GROUP_CLOCK_PCI_EXPRESS_0_ADVANCED_PERIPHERAL_BUS: ClockId<SystemTopGroup> =
    ClockId::new(9);

/// **`JH7110_STGCLK_PCIE0_TL`** \[clock-ids\], **10**: the `STG` domain's clock 10, at byte offset `0x28`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_PCIE0_TL")]
pub const SYSTEM_TOP_GROUP_CLOCK_PCI_EXPRESS_0_TL: ClockId<SystemTopGroup> = ClockId::new(10);

/// **`JH7110_STGCLK_PCIE1_AXI_MST0`** \[clock-ids\], **11**: the `STG` domain's clock 11, at byte offset `0x2c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_PCIE1_AXI_MST0")]
pub const SYSTEM_TOP_GROUP_CLOCK_PCI_EXPRESS_1_ADVANCED_EXTENSIBLE_INTERFACE_MANAGER_0: ClockId<
    SystemTopGroup,
> = ClockId::new(11);

/// **`JH7110_STGCLK_PCIE1_APB`** \[clock-ids\], **12**: the `STG` domain's clock 12, at byte offset `0x30`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_PCIE1_APB")]
pub const SYSTEM_TOP_GROUP_CLOCK_PCI_EXPRESS_1_ADVANCED_PERIPHERAL_BUS: ClockId<SystemTopGroup> =
    ClockId::new(12);

/// **`JH7110_STGCLK_PCIE1_TL`** \[clock-ids\], **13**: the `STG` domain's clock 13, at byte offset `0x34`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_PCIE1_TL")]
pub const SYSTEM_TOP_GROUP_CLOCK_PCI_EXPRESS_1_TL: ClockId<SystemTopGroup> = ClockId::new(13);

/// **`JH7110_STGCLK_PCIE_SLV_MAIN`** \[clock-ids\], **14**: the `STG` domain's clock 14, at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_PCIE_SLV_MAIN")]
pub const SYSTEM_TOP_GROUP_CLOCK_PCI_EXPRESS_SUBORDINATE_MAIN: ClockId<SystemTopGroup> =
    ClockId::new(14);

/// **`JH7110_STGCLK_GRP0_MAIN`** \[clock-ids\], **17**: the `STG` domain's clock 17, at byte offset `0x44`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_GRP0_MAIN")]
pub const SYSTEM_TOP_GROUP_CLOCK_GROUP_0_MAIN: ClockId<SystemTopGroup> = ClockId::new(17);

/// **`JH7110_STGCLK_GRP0_BUS`** \[clock-ids\], **18**: the `STG` domain's clock 18, at byte offset `0x48`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_GRP0_BUS")]
pub const SYSTEM_TOP_GROUP_CLOCK_GROUP_0_BUS: ClockId<SystemTopGroup> = ClockId::new(18);

/// **`JH7110_STGCLK_GRP0_STG`** \[clock-ids\], **19**: the `STG` domain's clock 19, at byte offset `0x4c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_GRP0_STG")]
pub const SYSTEM_TOP_GROUP_CLOCK_GROUP_0_SYSTEM_TOP_GROUP: ClockId<SystemTopGroup> =
    ClockId::new(19);

/// **`JH7110_STGCLK_GRP1_MAIN`** \[clock-ids\], **20**: the `STG` domain's clock 20, at byte offset `0x50`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_GRP1_MAIN")]
pub const SYSTEM_TOP_GROUP_CLOCK_GROUP_1_MAIN: ClockId<SystemTopGroup> = ClockId::new(20);

/// **`JH7110_STGCLK_GRP1_BUS`** \[clock-ids\], **21**: the `STG` domain's clock 21, at byte offset `0x54`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_GRP1_BUS")]
pub const SYSTEM_TOP_GROUP_CLOCK_GROUP_1_BUS: ClockId<SystemTopGroup> = ClockId::new(21);

/// **`JH7110_STGCLK_GRP1_STG`** \[clock-ids\], **22**: the `STG` domain's clock 22, at byte offset `0x58`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_GRP1_STG")]
pub const SYSTEM_TOP_GROUP_CLOCK_GROUP_1_SYSTEM_TOP_GROUP: ClockId<SystemTopGroup> =
    ClockId::new(22);

/// **`JH7110_STGCLK_GRP1_HIFI`** \[clock-ids\], **23**: the `STG` domain's clock 23, at byte offset `0x5c`.
/// The group-1 matrix interconnect's binding and Linux port name (`mtrx_grp1_hifi`), not a product name.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_GRP1_HIFI")]
pub const SYSTEM_TOP_GROUP_CLOCK_GROUP_1_HIFI: ClockId<SystemTopGroup> = ClockId::new(23);

/// **`JH7110_STGCLK_E2_RTC`** \[clock-ids\], **24**: the `STG` domain's clock 24, at byte offset `0x60`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_E2_RTC")]
pub const SYSTEM_TOP_GROUP_CLOCK_E2_REAL_TIME_CLOCK: ClockId<SystemTopGroup> = ClockId::new(24);

/// **`JH7110_STGCLK_E2_CORE`** \[clock-ids\], **25**: the `STG` domain's clock 25, at byte offset `0x64`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_E2_CORE")]
pub const SYSTEM_TOP_GROUP_CLOCK_E2_CORE: ClockId<SystemTopGroup> = ClockId::new(25);

/// **`JH7110_STGCLK_E2_DBG`** \[clock-ids\], **26**: the `STG` domain's clock 26, at byte offset `0x68`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_E2_DBG")]
pub const SYSTEM_TOP_GROUP_CLOCK_E2_DEBUG: ClockId<SystemTopGroup> = ClockId::new(26);

/// **`JH7110_STGCLK_DMA1P_AXI`** \[clock-ids\], **27**: the `STG` domain's clock 27, at byte offset `0x6c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_DMA1P_AXI")]
pub const SYSTEM_TOP_GROUP_CLOCK_DIRECT_MEMORY_ACCESS_CONTROLLER_1P_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<
    SystemTopGroup,
> = ClockId::new(27);

/// **`JH7110_STGCLK_DMA1P_AHB`** \[clock-ids\], **28**: the `STG` domain's clock 28, at byte offset `0x70`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGCLK_DMA1P_AHB")]
pub const SYSTEM_TOP_GROUP_CLOCK_DIRECT_MEMORY_ACCESS_CONTROLLER_1P_ADVANCED_HIGH_PERFORMANCE_BUS: ClockId<
    SystemTopGroup,
> = ClockId::new(28);

/// Every clock the `STGCLK` binding names, in binding order, for the test that reads the header.
#[cfg(test)]
pub(crate) const SYSTEM_TOP_GROUP_CLOCKS: &[(&str, ClockId<SystemTopGroup>)] = &[
    (
        "JH7110_STGCLK_HIFI4_CLK_CORE",
        SYSTEM_TOP_GROUP_CLOCK_HIFI4_DIGITAL_SIGNAL_PROCESSOR_CLOCK_CORE,
    ),
    (
        "JH7110_STGCLK_USB0_APB",
        SYSTEM_TOP_GROUP_CLOCK_USB_0_ADVANCED_PERIPHERAL_BUS,
    ),
    (
        "JH7110_STGCLK_USB0_UTMI_APB",
        SYSTEM_TOP_GROUP_CLOCK_USB_0_TRANSCEIVER_MACROCELL_INTERFACE_ADVANCED_PERIPHERAL_BUS,
    ),
    (
        "JH7110_STGCLK_USB0_AXI",
        SYSTEM_TOP_GROUP_CLOCK_USB_0_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
    (
        "JH7110_STGCLK_USB0_LPM",
        SYSTEM_TOP_GROUP_CLOCK_USB_0_LINK_POWER_MANAGEMENT,
    ),
    (
        "JH7110_STGCLK_USB0_STB",
        SYSTEM_TOP_GROUP_CLOCK_USB_0_STANDBY,
    ),
    (
        "JH7110_STGCLK_USB0_APP_125",
        SYSTEM_TOP_GROUP_CLOCK_USB_0_APPLICATION_125_MEGAHERTZ,
    ),
    (
        "JH7110_STGCLK_USB0_REFCLK",
        SYSTEM_TOP_GROUP_CLOCK_USB_0_REFERENCE_CLOCK,
    ),
    (
        "JH7110_STGCLK_PCIE0_AXI_MST0",
        SYSTEM_TOP_GROUP_CLOCK_PCI_EXPRESS_0_ADVANCED_EXTENSIBLE_INTERFACE_MANAGER_0,
    ),
    (
        "JH7110_STGCLK_PCIE0_APB",
        SYSTEM_TOP_GROUP_CLOCK_PCI_EXPRESS_0_ADVANCED_PERIPHERAL_BUS,
    ),
    (
        "JH7110_STGCLK_PCIE0_TL",
        SYSTEM_TOP_GROUP_CLOCK_PCI_EXPRESS_0_TL,
    ),
    (
        "JH7110_STGCLK_PCIE1_AXI_MST0",
        SYSTEM_TOP_GROUP_CLOCK_PCI_EXPRESS_1_ADVANCED_EXTENSIBLE_INTERFACE_MANAGER_0,
    ),
    (
        "JH7110_STGCLK_PCIE1_APB",
        SYSTEM_TOP_GROUP_CLOCK_PCI_EXPRESS_1_ADVANCED_PERIPHERAL_BUS,
    ),
    (
        "JH7110_STGCLK_PCIE1_TL",
        SYSTEM_TOP_GROUP_CLOCK_PCI_EXPRESS_1_TL,
    ),
    (
        "JH7110_STGCLK_PCIE_SLV_MAIN",
        SYSTEM_TOP_GROUP_CLOCK_PCI_EXPRESS_SUBORDINATE_MAIN,
    ),
    (
        "JH7110_STGCLK_SEC_AHB",
        SYSTEM_TOP_GROUP_CLOCK_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS,
    ),
    (
        "JH7110_STGCLK_SEC_MISC_AHB",
        SYSTEM_TOP_GROUP_CLOCK_SECURITY_MISCELLANEOUS_ADVANCED_HIGH_PERFORMANCE_BUS,
    ),
    (
        "JH7110_STGCLK_GRP0_MAIN",
        SYSTEM_TOP_GROUP_CLOCK_GROUP_0_MAIN,
    ),
    ("JH7110_STGCLK_GRP0_BUS", SYSTEM_TOP_GROUP_CLOCK_GROUP_0_BUS),
    (
        "JH7110_STGCLK_GRP0_STG",
        SYSTEM_TOP_GROUP_CLOCK_GROUP_0_SYSTEM_TOP_GROUP,
    ),
    (
        "JH7110_STGCLK_GRP1_MAIN",
        SYSTEM_TOP_GROUP_CLOCK_GROUP_1_MAIN,
    ),
    ("JH7110_STGCLK_GRP1_BUS", SYSTEM_TOP_GROUP_CLOCK_GROUP_1_BUS),
    (
        "JH7110_STGCLK_GRP1_STG",
        SYSTEM_TOP_GROUP_CLOCK_GROUP_1_SYSTEM_TOP_GROUP,
    ),
    (
        "JH7110_STGCLK_GRP1_HIFI",
        SYSTEM_TOP_GROUP_CLOCK_GROUP_1_HIFI,
    ),
    (
        "JH7110_STGCLK_E2_RTC",
        SYSTEM_TOP_GROUP_CLOCK_E2_REAL_TIME_CLOCK,
    ),
    ("JH7110_STGCLK_E2_CORE", SYSTEM_TOP_GROUP_CLOCK_E2_CORE),
    ("JH7110_STGCLK_E2_DBG", SYSTEM_TOP_GROUP_CLOCK_E2_DEBUG),
    (
        "JH7110_STGCLK_DMA1P_AXI",
        SYSTEM_TOP_GROUP_CLOCK_DIRECT_MEMORY_ACCESS_CONTROLLER_1P_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
    (
        "JH7110_STGCLK_DMA1P_AHB",
        SYSTEM_TOP_GROUP_CLOCK_DIRECT_MEMORY_ACCESS_CONTROLLER_1P_ADVANCED_HIGH_PERFORMANCE_BUS,
    ),
];

// ===== AONCLK =====

/// **`JH7110_AONCLK_OSC_DIV4`** \[clock-ids\], **0**: the `AON` domain's clock 0, at byte offset `0x00`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_AONCLK_OSC_DIV4")]
pub const ALWAYS_ON_CLOCK_OSCILLATOR_DIVIDE_BY_4: ClockId<AlwaysOn> = ClockId::new(0);

/// **`JH7110_AONCLK_APB_FUNC`** \[clock-ids\], **1**: the `AON` domain's clock 1, at byte offset `0x04`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_AONCLK_APB_FUNC")]
pub const ALWAYS_ON_CLOCK_ADVANCED_PERIPHERAL_BUS_FUNCTION: ClockId<AlwaysOn> = ClockId::new(1);

/// **`JH7110_AONCLK_GMAC0_TX_INV`** \[clock-ids\], **6**: the `AON` domain's clock 6, at byte offset `0x18`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_AONCLK_GMAC0_TX_INV")]
pub const ALWAYS_ON_CLOCK_GMAC0_TRANSMIT_INVERTED: ClockId<AlwaysOn> = ClockId::new(6);

/// **`JH7110_AONCLK_GMAC0_RX`** \[clock-ids\], **7**: the `AON` domain's clock 7, at byte offset `0x1c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_AONCLK_GMAC0_RX")]
pub const ALWAYS_ON_CLOCK_GMAC0_RECEIVE: ClockId<AlwaysOn> = ClockId::new(7);

/// **`JH7110_AONCLK_GMAC0_RX_INV`** \[clock-ids\], **8**: the `AON` domain's clock 8, at byte offset `0x20`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_AONCLK_GMAC0_RX_INV")]
pub const ALWAYS_ON_CLOCK_GMAC0_RECEIVE_INVERTED: ClockId<AlwaysOn> = ClockId::new(8);

/// **`JH7110_AONCLK_OTPC_APB`** \[clock-ids\], **9**: the `AON` domain's clock 9, at byte offset `0x24`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_AONCLK_OTPC_APB")]
pub const ALWAYS_ON_CLOCK_ONE_TIME_PROGRAMMABLE_CONTROLLER_ADVANCED_PERIPHERAL_BUS: ClockId<
    AlwaysOn,
> = ClockId::new(9);

/// **`JH7110_AONCLK_RTC_APB`** \[clock-ids\], **10**: the `AON` domain's clock 10, at byte offset `0x28`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_AONCLK_RTC_APB")]
pub const ALWAYS_ON_CLOCK_REAL_TIME_CLOCK_ADVANCED_PERIPHERAL_BUS: ClockId<AlwaysOn> =
    ClockId::new(10);

/// **`JH7110_AONCLK_RTC_INTERNAL`** \[clock-ids\], **11**: the `AON` domain's clock 11, at byte offset `0x2c`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_AONCLK_RTC_INTERNAL")]
pub const ALWAYS_ON_CLOCK_REAL_TIME_CLOCK_INTERNAL: ClockId<AlwaysOn> = ClockId::new(11);

/// **`JH7110_AONCLK_RTC_32K`** \[clock-ids\], **12**: the `AON` domain's clock 12, at byte offset `0x30`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_AONCLK_RTC_32K")]
pub const ALWAYS_ON_CLOCK_REAL_TIME_CLOCK_32_KILOHERTZ: ClockId<AlwaysOn> = ClockId::new(12);

/// **`JH7110_AONCLK_RTC_CAL`** \[clock-ids\], **13**: the `AON` domain's clock 13, at byte offset `0x34`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_AONCLK_RTC_CAL")]
pub const ALWAYS_ON_CLOCK_REAL_TIME_CLOCK_CALIBRATION: ClockId<AlwaysOn> = ClockId::new(13);

/// Every clock the `AONCLK` binding names, in binding order, for the test that reads the header.
#[cfg(test)]
pub(crate) const ALWAYS_ON_CLOCKS: &[(&str, ClockId<AlwaysOn>)] = &[
    (
        "JH7110_AONCLK_OSC_DIV4",
        ALWAYS_ON_CLOCK_OSCILLATOR_DIVIDE_BY_4,
    ),
    (
        "JH7110_AONCLK_APB_FUNC",
        ALWAYS_ON_CLOCK_ADVANCED_PERIPHERAL_BUS_FUNCTION,
    ),
    (
        "JH7110_AONCLK_GMAC0_AHB",
        ALWAYS_ON_CLOCK_GMAC0_ADVANCED_HIGH_PERFORMANCE_BUS,
    ),
    (
        "JH7110_AONCLK_GMAC0_AXI",
        ALWAYS_ON_CLOCK_GMAC0_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
    (
        "JH7110_AONCLK_GMAC0_RMII_RTX",
        ALWAYS_ON_CLOCK_GMAC0_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX,
    ),
    ("JH7110_AONCLK_GMAC0_TX", ALWAYS_ON_CLOCK_GMAC0_TRANSMIT),
    (
        "JH7110_AONCLK_GMAC0_TX_INV",
        ALWAYS_ON_CLOCK_GMAC0_TRANSMIT_INVERTED,
    ),
    ("JH7110_AONCLK_GMAC0_RX", ALWAYS_ON_CLOCK_GMAC0_RECEIVE),
    (
        "JH7110_AONCLK_GMAC0_RX_INV",
        ALWAYS_ON_CLOCK_GMAC0_RECEIVE_INVERTED,
    ),
    (
        "JH7110_AONCLK_OTPC_APB",
        ALWAYS_ON_CLOCK_ONE_TIME_PROGRAMMABLE_CONTROLLER_ADVANCED_PERIPHERAL_BUS,
    ),
    (
        "JH7110_AONCLK_RTC_APB",
        ALWAYS_ON_CLOCK_REAL_TIME_CLOCK_ADVANCED_PERIPHERAL_BUS,
    ),
    (
        "JH7110_AONCLK_RTC_INTERNAL",
        ALWAYS_ON_CLOCK_REAL_TIME_CLOCK_INTERNAL,
    ),
    (
        "JH7110_AONCLK_RTC_32K",
        ALWAYS_ON_CLOCK_REAL_TIME_CLOCK_32_KILOHERTZ,
    ),
    (
        "JH7110_AONCLK_RTC_CAL",
        ALWAYS_ON_CLOCK_REAL_TIME_CLOCK_CALIBRATION,
    ),
];
