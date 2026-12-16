//! **Every reset the upstream bindings name in the system, System-Top-Group and always-on domains.**
//!
//! The `SYS` (system), `STG` (System-Top-Group) and `AON` (always-on) domains number their
//! resets in the upstream device-tree bindings, `JH7110_SYSRST_*`, `JH7110_STGRST_*` and
//! `JH7110_AONRST_*` (\[reset-ids\]).
//! Each constant is one number of one domain, typed by that domain, so a reset of one domain
//! cannot be handed to another domain's window.
//!
//! The crate documentation's section on the names gives the expansion of each abbreviation.

use crate::*;

// ===== SYSRST =====

/// **`JH7110_SYSRST_JTAG_APB`** \[reset-ids\], **0**: the `SYS` domain's reset 0, bit 0 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_JTAG_APB")]
pub const SYSTEM_RESET_JOINT_TEST_ACTION_GROUP_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(0);

/// **`JH7110_SYSRST_SYSCON_APB`** \[reset-ids\], **1**: the `SYS` domain's reset 1, bit 1 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_SYSCON_APB")]
pub const SYSTEM_RESET_SYSTEM_CONTROLLER_ADVANCED_PERIPHERAL_BUS: ResetId<System> = ResetId::new(1);

/// **`JH7110_SYSRST_IOMUX_APB`** \[reset-ids\], **2**: the `SYS` domain's reset 2, bit 2 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_IOMUX_APB")]
pub const SYSTEM_RESET_IO_MULTIPLEXER_ADVANCED_PERIPHERAL_BUS: ResetId<System> = ResetId::new(2);

/// **`JH7110_SYSRST_BUS`** \[reset-ids\], **3**: the `SYS` domain's reset 3, bit 3 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_BUS")]
pub const SYSTEM_RESET_BUS: ResetId<System> = ResetId::new(3);

/// **`JH7110_SYSRST_DEBUG`** \[reset-ids\], **4**: the `SYS` domain's reset 4, bit 4 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_DEBUG")]
pub const SYSTEM_RESET_DEBUG: ResetId<System> = ResetId::new(4);

/// **`JH7110_SYSRST_CORE0`** \[reset-ids\], **5**: the `SYS` domain's reset 5, bit 5 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CORE0")]
pub const SYSTEM_RESET_CORE0: ResetId<System> = ResetId::new(5);

/// **`JH7110_SYSRST_CORE1`** \[reset-ids\], **6**: the `SYS` domain's reset 6, bit 6 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CORE1")]
pub const SYSTEM_RESET_CORE1: ResetId<System> = ResetId::new(6);

/// **`JH7110_SYSRST_CORE2`** \[reset-ids\], **7**: the `SYS` domain's reset 7, bit 7 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CORE2")]
pub const SYSTEM_RESET_CORE2: ResetId<System> = ResetId::new(7);

/// **`JH7110_SYSRST_CORE3`** \[reset-ids\], **8**: the `SYS` domain's reset 8, bit 8 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CORE3")]
pub const SYSTEM_RESET_CORE3: ResetId<System> = ResetId::new(8);

/// **`JH7110_SYSRST_CORE4`** \[reset-ids\], **9**: the `SYS` domain's reset 9, bit 9 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CORE4")]
pub const SYSTEM_RESET_CORE4: ResetId<System> = ResetId::new(9);

/// **`JH7110_SYSRST_CORE0_ST`** \[reset-ids\], **10**: the `SYS` domain's reset 10, bit 10 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CORE0_ST")]
pub const SYSTEM_RESET_CORE0_ST: ResetId<System> = ResetId::new(10);

/// **`JH7110_SYSRST_CORE1_ST`** \[reset-ids\], **11**: the `SYS` domain's reset 11, bit 11 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CORE1_ST")]
pub const SYSTEM_RESET_CORE1_ST: ResetId<System> = ResetId::new(11);

/// **`JH7110_SYSRST_CORE2_ST`** \[reset-ids\], **12**: the `SYS` domain's reset 12, bit 12 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CORE2_ST")]
pub const SYSTEM_RESET_CORE2_ST: ResetId<System> = ResetId::new(12);

/// **`JH7110_SYSRST_CORE3_ST`** \[reset-ids\], **13**: the `SYS` domain's reset 13, bit 13 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CORE3_ST")]
pub const SYSTEM_RESET_CORE3_ST: ResetId<System> = ResetId::new(13);

/// **`JH7110_SYSRST_CORE4_ST`** \[reset-ids\], **14**: the `SYS` domain's reset 14, bit 14 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CORE4_ST")]
pub const SYSTEM_RESET_CORE4_ST: ResetId<System> = ResetId::new(14);

/// **`JH7110_SYSRST_TRACE0`** \[reset-ids\], **15**: the `SYS` domain's reset 15, bit 15 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_TRACE0")]
pub const SYSTEM_RESET_TRACE0: ResetId<System> = ResetId::new(15);

/// **`JH7110_SYSRST_TRACE1`** \[reset-ids\], **16**: the `SYS` domain's reset 16, bit 16 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_TRACE1")]
pub const SYSTEM_RESET_TRACE1: ResetId<System> = ResetId::new(16);

/// **`JH7110_SYSRST_TRACE2`** \[reset-ids\], **17**: the `SYS` domain's reset 17, bit 17 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_TRACE2")]
pub const SYSTEM_RESET_TRACE2: ResetId<System> = ResetId::new(17);

/// **`JH7110_SYSRST_TRACE3`** \[reset-ids\], **18**: the `SYS` domain's reset 18, bit 18 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_TRACE3")]
pub const SYSTEM_RESET_TRACE3: ResetId<System> = ResetId::new(18);

/// **`JH7110_SYSRST_TRACE4`** \[reset-ids\], **19**: the `SYS` domain's reset 19, bit 19 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_TRACE4")]
pub const SYSTEM_RESET_TRACE4: ResetId<System> = ResetId::new(19);

/// **`JH7110_SYSRST_TRACE_COM`** \[reset-ids\], **20**: the `SYS` domain's reset 20, bit 20 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_TRACE_COM")]
pub const SYSTEM_RESET_TRACE_COM: ResetId<System> = ResetId::new(20);

/// **`JH7110_SYSRST_GPU_APB`** \[reset-ids\], **21**: the `SYS` domain's reset 21, bit 21 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_GPU_APB")]
pub const SYSTEM_RESET_GPU_ADVANCED_PERIPHERAL_BUS: ResetId<System> = ResetId::new(21);

/// **`JH7110_SYSRST_GPU_DOMA`** \[reset-ids\], **22**: the `SYS` domain's reset 22, bit 22 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_GPU_DOMA")]
pub const SYSTEM_RESET_GPU_DOMA: ResetId<System> = ResetId::new(22);

/// **`JH7110_SYSRST_NOC_BUS_APB`** \[reset-ids\], **23**: the `SYS` domain's reset 23, bit 23 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_NOC_BUS_APB")]
pub const SYSTEM_RESET_NETWORK_ON_CHIP_BUS_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(23);

/// **`JH7110_SYSRST_NOC_BUS_AXICFG0_AXI`** \[reset-ids\], **24**: the `SYS` domain's reset 24, bit 24 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_NOC_BUS_AXICFG0_AXI")]
pub const SYSTEM_RESET_NETWORK_ON_CHIP_BUS_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0_ADVANCED_EXTENSIBLE_INTERFACE: ResetId<System> = ResetId::new(24);

/// **`JH7110_SYSRST_NOC_BUS_CPU_AXI`** \[reset-ids\], **25**: the `SYS` domain's reset 25, bit 25 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_NOC_BUS_CPU_AXI")]
pub const SYSTEM_RESET_NETWORK_ON_CHIP_BUS_CPU_ADVANCED_EXTENSIBLE_INTERFACE: ResetId<System> =
    ResetId::new(25);

/// **`JH7110_SYSRST_NOC_BUS_DISP_AXI`** \[reset-ids\], **26**: the `SYS` domain's reset 26, bit 26 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_NOC_BUS_DISP_AXI")]
pub const SYSTEM_RESET_NETWORK_ON_CHIP_BUS_DISPLAY_ADVANCED_EXTENSIBLE_INTERFACE: ResetId<System> =
    ResetId::new(26);

/// **`JH7110_SYSRST_NOC_BUS_GPU_AXI`** \[reset-ids\], **27**: the `SYS` domain's reset 27, bit 27 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_NOC_BUS_GPU_AXI")]
pub const SYSTEM_RESET_NETWORK_ON_CHIP_BUS_GPU_ADVANCED_EXTENSIBLE_INTERFACE: ResetId<System> =
    ResetId::new(27);

/// **`JH7110_SYSRST_NOC_BUS_ISP_AXI`** \[reset-ids\], **28**: the `SYS` domain's reset 28, bit 28 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_NOC_BUS_ISP_AXI")]
pub const SYSTEM_RESET_NETWORK_ON_CHIP_BUS_IMAGE_SIGNAL_PROCESSOR_ADVANCED_EXTENSIBLE_INTERFACE:
    ResetId<System> = ResetId::new(28);

/// **`JH7110_SYSRST_NOC_BUS_DDRC`** \[reset-ids\], **29**: the `SYS` domain's reset 29, bit 29 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_NOC_BUS_DDRC")]
pub const SYSTEM_RESET_NETWORK_ON_CHIP_BUS_DOUBLE_DATA_RATE_CONTROLLER: ResetId<System> =
    ResetId::new(29);

/// **`JH7110_SYSRST_NOC_BUS_VDEC_AXI`** \[reset-ids\], **31**: the `SYS` domain's reset 31, bit 31 of the word at byte offset `0x2f8`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_NOC_BUS_VDEC_AXI")]
pub const SYSTEM_RESET_NETWORK_ON_CHIP_BUS_VIDEO_DECODER_ADVANCED_EXTENSIBLE_INTERFACE: ResetId<
    System,
> = ResetId::new(31);

/// **`JH7110_SYSRST_NOC_BUS_VENC_AXI`** \[reset-ids\], **32**: the `SYS` domain's reset 32, bit 0 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_NOC_BUS_VENC_AXI")]
pub const SYSTEM_RESET_NETWORK_ON_CHIP_BUS_VIDEO_ENCODER_ADVANCED_EXTENSIBLE_INTERFACE: ResetId<
    System,
> = ResetId::new(32);

/// **`JH7110_SYSRST_AXI_CFG1_AHB`** \[reset-ids\], **33**: the `SYS` domain's reset 33, bit 1 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_AXI_CFG1_AHB")]
pub const SYSTEM_RESET_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_1_ADVANCED_HIGH_PERFORMANCE_BUS: ResetId<System> = ResetId::new(33);

/// **`JH7110_SYSRST_AXI_CFG1_MAIN`** \[reset-ids\], **34**: the `SYS` domain's reset 34, bit 2 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_AXI_CFG1_MAIN")]
pub const SYSTEM_RESET_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_1_MAIN: ResetId<System> =
    ResetId::new(34);

/// **`JH7110_SYSRST_AXI_CFG0_MAIN`** \[reset-ids\], **35**: the `SYS` domain's reset 35, bit 3 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_AXI_CFG0_MAIN")]
pub const SYSTEM_RESET_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0_MAIN: ResetId<System> =
    ResetId::new(35);

/// **`JH7110_SYSRST_AXI_CFG0_MAIN_DIV`** \[reset-ids\], **36**: the `SYS` domain's reset 36, bit 4 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_AXI_CFG0_MAIN_DIV")]
pub const SYSTEM_RESET_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0_MAIN_DIVIDER: ResetId<System> =
    ResetId::new(36);

/// **`JH7110_SYSRST_AXI_CFG0_HIFI4`** \[reset-ids\], **37**: the `SYS` domain's reset 37, bit 5 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_AXI_CFG0_HIFI4")]
pub const SYSTEM_RESET_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0_HIFI4_DIGITAL_SIGNAL_PROCESSOR: ResetId<System> =
    ResetId::new(37);

/// **`JH7110_SYSRST_DDR_AXI`** \[reset-ids\], **38**: the `SYS` domain's reset 38, bit 6 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_DDR_AXI")]
pub const SYSTEM_RESET_DOUBLE_DATA_RATE_ADVANCED_EXTENSIBLE_INTERFACE: ResetId<System> =
    ResetId::new(38);

/// **`JH7110_SYSRST_DDR_OSC`** \[reset-ids\], **39**: the `SYS` domain's reset 39, bit 7 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_DDR_OSC")]
pub const SYSTEM_RESET_DOUBLE_DATA_RATE_OSCILLATOR: ResetId<System> = ResetId::new(39);

/// **`JH7110_SYSRST_DDR_APB`** \[reset-ids\], **40**: the `SYS` domain's reset 40, bit 8 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_DDR_APB")]
pub const SYSTEM_RESET_DOUBLE_DATA_RATE_ADVANCED_PERIPHERAL_BUS: ResetId<System> = ResetId::new(40);

/// **`JH7110_SYSRST_ISP_TOP`** \[reset-ids\], **41**: the `SYS` domain's reset 41, bit 9 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_ISP_TOP")]
pub const SYSTEM_RESET_IMAGE_SIGNAL_PROCESSOR_TOP: ResetId<System> = ResetId::new(41);

/// **`JH7110_SYSRST_ISP_TOP_AXI`** \[reset-ids\], **42**: the `SYS` domain's reset 42, bit 10 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_ISP_TOP_AXI")]
pub const SYSTEM_RESET_IMAGE_SIGNAL_PROCESSOR_TOP_ADVANCED_EXTENSIBLE_INTERFACE: ResetId<System> =
    ResetId::new(42);

/// **`JH7110_SYSRST_VOUT_TOP_SRC`** \[reset-ids\], **43**: the `SYS` domain's reset 43, bit 11 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_VOUT_TOP_SRC")]
pub const SYSTEM_RESET_VIDEO_OUTPUT_TOP_SOURCE: ResetId<System> = ResetId::new(43);

/// **`JH7110_SYSRST_CODAJ12_AXI`** \[reset-ids\], **44**: the `SYS` domain's reset 44, bit 12 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CODAJ12_AXI")]
pub const SYSTEM_RESET_CODAJ12_ADVANCED_EXTENSIBLE_INTERFACE: ResetId<System> = ResetId::new(44);

/// **`JH7110_SYSRST_CODAJ12_CORE`** \[reset-ids\], **45**: the `SYS` domain's reset 45, bit 13 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CODAJ12_CORE")]
pub const SYSTEM_RESET_CODAJ12_CORE: ResetId<System> = ResetId::new(45);

/// **`JH7110_SYSRST_CODAJ12_APB`** \[reset-ids\], **46**: the `SYS` domain's reset 46, bit 14 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CODAJ12_APB")]
pub const SYSTEM_RESET_CODAJ12_ADVANCED_PERIPHERAL_BUS: ResetId<System> = ResetId::new(46);

/// **`JH7110_SYSRST_WAVE511_AXI`** \[reset-ids\], **47**: the `SYS` domain's reset 47, bit 15 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_WAVE511_AXI")]
pub const SYSTEM_RESET_WAVE511_ADVANCED_EXTENSIBLE_INTERFACE: ResetId<System> = ResetId::new(47);

/// **`JH7110_SYSRST_WAVE511_BPU`** \[reset-ids\], **48**: the `SYS` domain's reset 48, bit 16 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_WAVE511_BPU")]
pub const SYSTEM_RESET_WAVE511_BPU: ResetId<System> = ResetId::new(48);

/// **`JH7110_SYSRST_WAVE511_VCE`** \[reset-ids\], **49**: the `SYS` domain's reset 49, bit 17 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_WAVE511_VCE")]
pub const SYSTEM_RESET_WAVE511_VCE: ResetId<System> = ResetId::new(49);

/// **`JH7110_SYSRST_WAVE511_APB`** \[reset-ids\], **50**: the `SYS` domain's reset 50, bit 18 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_WAVE511_APB")]
pub const SYSTEM_RESET_WAVE511_ADVANCED_PERIPHERAL_BUS: ResetId<System> = ResetId::new(50);

/// **`JH7110_SYSRST_VDEC_JPG`** \[reset-ids\], **51**: the `SYS` domain's reset 51, bit 19 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_VDEC_JPG")]
pub const SYSTEM_RESET_VIDEO_DECODER_JPEG: ResetId<System> = ResetId::new(51);

/// **`JH7110_SYSRST_VDEC_MAIN`** \[reset-ids\], **52**: the `SYS` domain's reset 52, bit 20 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_VDEC_MAIN")]
pub const SYSTEM_RESET_VIDEO_DECODER_MAIN: ResetId<System> = ResetId::new(52);

/// **`JH7110_SYSRST_AXIMEM0_AXI`** \[reset-ids\], **53**: the `SYS` domain's reset 53, bit 21 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_AXIMEM0_AXI")]
pub const SYSTEM_RESET_ADVANCED_EXTENSIBLE_INTERFACE_MEMORY_0_ADVANCED_EXTENSIBLE_INTERFACE:
    ResetId<System> = ResetId::new(53);

/// **`JH7110_SYSRST_WAVE420L_AXI`** \[reset-ids\], **54**: the `SYS` domain's reset 54, bit 22 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_WAVE420L_AXI")]
pub const SYSTEM_RESET_WAVE420L_ADVANCED_EXTENSIBLE_INTERFACE: ResetId<System> = ResetId::new(54);

/// **`JH7110_SYSRST_WAVE420L_BPU`** \[reset-ids\], **55**: the `SYS` domain's reset 55, bit 23 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_WAVE420L_BPU")]
pub const SYSTEM_RESET_WAVE420L_BPU: ResetId<System> = ResetId::new(55);

/// **`JH7110_SYSRST_WAVE420L_VCE`** \[reset-ids\], **56**: the `SYS` domain's reset 56, bit 24 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_WAVE420L_VCE")]
pub const SYSTEM_RESET_WAVE420L_VCE: ResetId<System> = ResetId::new(56);

/// **`JH7110_SYSRST_WAVE420L_APB`** \[reset-ids\], **57**: the `SYS` domain's reset 57, bit 25 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_WAVE420L_APB")]
pub const SYSTEM_RESET_WAVE420L_ADVANCED_PERIPHERAL_BUS: ResetId<System> = ResetId::new(57);

/// **`JH7110_SYSRST_AXIMEM1_AXI`** \[reset-ids\], **58**: the `SYS` domain's reset 58, bit 26 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_AXIMEM1_AXI")]
pub const SYSTEM_RESET_ADVANCED_EXTENSIBLE_INTERFACE_MEMORY_1_ADVANCED_EXTENSIBLE_INTERFACE:
    ResetId<System> = ResetId::new(58);

/// **`JH7110_SYSRST_AXIMEM2_AXI`** \[reset-ids\], **59**: the `SYS` domain's reset 59, bit 27 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_AXIMEM2_AXI")]
pub const SYSTEM_RESET_ADVANCED_EXTENSIBLE_INTERFACE_MEMORY_2_ADVANCED_EXTENSIBLE_INTERFACE:
    ResetId<System> = ResetId::new(59);

/// **`JH7110_SYSRST_INTMEM`** \[reset-ids\], **60**: the `SYS` domain's reset 60, bit 28 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_INTMEM")]
pub const SYSTEM_RESET_INTERNAL_MEMORY: ResetId<System> = ResetId::new(60);

/// **`JH7110_SYSRST_QSPI_AHB`** \[reset-ids\], **61**: the `SYS` domain's reset 61, bit 29 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_QSPI_AHB")]
pub const SYSTEM_RESET_QUEUED_SERIAL_PERIPHERAL_INTERFACE_ADVANCED_HIGH_PERFORMANCE_BUS: ResetId<
    System,
> = ResetId::new(61);

/// **`JH7110_SYSRST_QSPI_APB`** \[reset-ids\], **62**: the `SYS` domain's reset 62, bit 30 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_QSPI_APB")]
pub const SYSTEM_RESET_QUEUED_SERIAL_PERIPHERAL_INTERFACE_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(62);

/// **`JH7110_SYSRST_QSPI_REF`** \[reset-ids\], **63**: the `SYS` domain's reset 63, bit 31 of the word at byte offset `0x2fc`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_QSPI_REF")]
pub const SYSTEM_RESET_QUEUED_SERIAL_PERIPHERAL_INTERFACE_REFERENCE: ResetId<System> =
    ResetId::new(63);

/// **`JH7110_SYSRST_GMAC1_AXI`** \[reset-ids\], **66**: the `SYS` domain's reset 66, bit 2 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_GMAC1_AXI")]
pub const SYSTEM_RESET_GMAC1_ADVANCED_EXTENSIBLE_INTERFACE: ResetId<System> = ResetId::new(66);

/// **`JH7110_SYSRST_GMAC1_AHB`** \[reset-ids\], **67**: the `SYS` domain's reset 67, bit 3 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_GMAC1_AHB")]
pub const SYSTEM_RESET_GMAC1_ADVANCED_HIGH_PERFORMANCE_BUS: ResetId<System> = ResetId::new(67);

/// **`JH7110_SYSRST_MAILBOX_APB`** \[reset-ids\], **68**: the `SYS` domain's reset 68, bit 4 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_MAILBOX_APB")]
pub const SYSTEM_RESET_MAILBOX_ADVANCED_PERIPHERAL_BUS: ResetId<System> = ResetId::new(68);

/// **`JH7110_SYSRST_SPI0_APB`** \[reset-ids\], **69**: the `SYS` domain's reset 69, bit 5 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_SPI0_APB")]
pub const SYSTEM_RESET_SERIAL_PERIPHERAL_INTERFACE_0_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(69);

/// **`JH7110_SYSRST_SPI1_APB`** \[reset-ids\], **70**: the `SYS` domain's reset 70, bit 6 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_SPI1_APB")]
pub const SYSTEM_RESET_SERIAL_PERIPHERAL_INTERFACE_1_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(70);

/// **`JH7110_SYSRST_SPI2_APB`** \[reset-ids\], **71**: the `SYS` domain's reset 71, bit 7 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_SPI2_APB")]
pub const SYSTEM_RESET_SERIAL_PERIPHERAL_INTERFACE_2_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(71);

/// **`JH7110_SYSRST_SPI3_APB`** \[reset-ids\], **72**: the `SYS` domain's reset 72, bit 8 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_SPI3_APB")]
pub const SYSTEM_RESET_SERIAL_PERIPHERAL_INTERFACE_3_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(72);

/// **`JH7110_SYSRST_SPI4_APB`** \[reset-ids\], **73**: the `SYS` domain's reset 73, bit 9 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_SPI4_APB")]
pub const SYSTEM_RESET_SERIAL_PERIPHERAL_INTERFACE_4_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(73);

/// **`JH7110_SYSRST_SPI5_APB`** \[reset-ids\], **74**: the `SYS` domain's reset 74, bit 10 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_SPI5_APB")]
pub const SYSTEM_RESET_SERIAL_PERIPHERAL_INTERFACE_5_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(74);

/// **`JH7110_SYSRST_SPI6_APB`** \[reset-ids\], **75**: the `SYS` domain's reset 75, bit 11 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_SPI6_APB")]
pub const SYSTEM_RESET_SERIAL_PERIPHERAL_INTERFACE_6_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(75);

/// **`JH7110_SYSRST_I2C0_APB`** \[reset-ids\], **76**: the `SYS` domain's reset 76, bit 12 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_I2C0_APB")]
pub const SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_0_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(76);

/// **`JH7110_SYSRST_I2C1_APB`** \[reset-ids\], **77**: the `SYS` domain's reset 77, bit 13 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_I2C1_APB")]
pub const SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_1_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(77);

/// **`JH7110_SYSRST_I2C2_APB`** \[reset-ids\], **78**: the `SYS` domain's reset 78, bit 14 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_I2C2_APB")]
pub const SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_2_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(78);

/// **`JH7110_SYSRST_I2C3_APB`** \[reset-ids\], **79**: the `SYS` domain's reset 79, bit 15 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_I2C3_APB")]
pub const SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_3_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(79);

/// **`JH7110_SYSRST_I2C4_APB`** \[reset-ids\], **80**: the `SYS` domain's reset 80, bit 16 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_I2C4_APB")]
pub const SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_4_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(80);

/// **`JH7110_SYSRST_I2C6_APB`** \[reset-ids\], **82**: the `SYS` domain's reset 82, bit 18 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_I2C6_APB")]
pub const SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_6_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(82);

/// **`JH7110_SYSRST_UART0_APB`** \[reset-ids\], **83**: the `SYS` domain's reset 83, bit 19 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_UART0_APB")]
pub const SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_0_ADVANCED_PERIPHERAL_BUS:
    ResetId<System> = ResetId::new(83);

/// **`JH7110_SYSRST_UART0_CORE`** \[reset-ids\], **84**: the `SYS` domain's reset 84, bit 20 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_UART0_CORE")]
pub const SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_0_CORE: ResetId<System> =
    ResetId::new(84);

/// **`JH7110_SYSRST_UART1_APB`** \[reset-ids\], **85**: the `SYS` domain's reset 85, bit 21 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_UART1_APB")]
pub const SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_1_ADVANCED_PERIPHERAL_BUS:
    ResetId<System> = ResetId::new(85);

/// **`JH7110_SYSRST_UART1_CORE`** \[reset-ids\], **86**: the `SYS` domain's reset 86, bit 22 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_UART1_CORE")]
pub const SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_1_CORE: ResetId<System> =
    ResetId::new(86);

/// **`JH7110_SYSRST_UART2_APB`** \[reset-ids\], **87**: the `SYS` domain's reset 87, bit 23 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_UART2_APB")]
pub const SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_2_ADVANCED_PERIPHERAL_BUS:
    ResetId<System> = ResetId::new(87);

/// **`JH7110_SYSRST_UART2_CORE`** \[reset-ids\], **88**: the `SYS` domain's reset 88, bit 24 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_UART2_CORE")]
pub const SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_2_CORE: ResetId<System> =
    ResetId::new(88);

/// **`JH7110_SYSRST_UART3_APB`** \[reset-ids\], **89**: the `SYS` domain's reset 89, bit 25 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_UART3_APB")]
pub const SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_3_ADVANCED_PERIPHERAL_BUS:
    ResetId<System> = ResetId::new(89);

/// **`JH7110_SYSRST_UART3_CORE`** \[reset-ids\], **90**: the `SYS` domain's reset 90, bit 26 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_UART3_CORE")]
pub const SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_3_CORE: ResetId<System> =
    ResetId::new(90);

/// **`JH7110_SYSRST_UART4_APB`** \[reset-ids\], **91**: the `SYS` domain's reset 91, bit 27 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_UART4_APB")]
pub const SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_4_ADVANCED_PERIPHERAL_BUS:
    ResetId<System> = ResetId::new(91);

/// **`JH7110_SYSRST_UART4_CORE`** \[reset-ids\], **92**: the `SYS` domain's reset 92, bit 28 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_UART4_CORE")]
pub const SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_4_CORE: ResetId<System> =
    ResetId::new(92);

/// **`JH7110_SYSRST_UART5_APB`** \[reset-ids\], **93**: the `SYS` domain's reset 93, bit 29 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_UART5_APB")]
pub const SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_5_ADVANCED_PERIPHERAL_BUS:
    ResetId<System> = ResetId::new(93);

/// **`JH7110_SYSRST_UART5_CORE`** \[reset-ids\], **94**: the `SYS` domain's reset 94, bit 30 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_UART5_CORE")]
pub const SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_5_CORE: ResetId<System> =
    ResetId::new(94);

/// **`JH7110_SYSRST_SPDIF_APB`** \[reset-ids\], **95**: the `SYS` domain's reset 95, bit 31 of the word at byte offset `0x300`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_SPDIF_APB")]
pub const SYSTEM_RESET_SONY_PHILIPS_DIGITAL_INTERFACE_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(95);

/// **`JH7110_SYSRST_PWMDAC_APB`** \[reset-ids\], **96**: the `SYS` domain's reset 96, bit 0 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_PWMDAC_APB")]
pub const SYSTEM_RESET_PULSE_WIDTH_MODULATION_DIGITAL_TO_ANALOG_CONVERTER_ADVANCED_PERIPHERAL_BUS: ResetId<System> = ResetId::new(96);

/// **`JH7110_SYSRST_PDM_DMIC`** \[reset-ids\], **97**: the `SYS` domain's reset 97, bit 1 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_PDM_DMIC")]
pub const SYSTEM_RESET_PULSE_DENSITY_MODULATION_DIGITAL_MICROPHONE: ResetId<System> =
    ResetId::new(97);

/// **`JH7110_SYSRST_PDM_APB`** \[reset-ids\], **98**: the `SYS` domain's reset 98, bit 2 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_PDM_APB")]
pub const SYSTEM_RESET_PULSE_DENSITY_MODULATION_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(98);

/// **`JH7110_SYSRST_I2SRX_APB`** \[reset-ids\], **99**: the `SYS` domain's reset 99, bit 3 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_I2SRX_APB")]
pub const SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_SOUND_RECEIVE_ADVANCED_PERIPHERAL_BUS: ResetId<
    System,
> = ResetId::new(99);

/// **`JH7110_SYSRST_I2SRX_BCLK`** \[reset-ids\], **100**: the `SYS` domain's reset 100, bit 4 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_I2SRX_BCLK")]
pub const SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_SOUND_RECEIVE_BIT_CLOCK: ResetId<System> =
    ResetId::new(100);

/// **`JH7110_SYSRST_I2STX0_APB`** \[reset-ids\], **101**: the `SYS` domain's reset 101, bit 5 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_I2STX0_APB")]
pub const SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_0_ADVANCED_PERIPHERAL_BUS: ResetId<
    System,
> = ResetId::new(101);

/// **`JH7110_SYSRST_I2STX0_BCLK`** \[reset-ids\], **102**: the `SYS` domain's reset 102, bit 6 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_I2STX0_BCLK")]
pub const SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_0_BIT_CLOCK: ResetId<System> =
    ResetId::new(102);

/// **`JH7110_SYSRST_I2STX1_APB`** \[reset-ids\], **103**: the `SYS` domain's reset 103, bit 7 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_I2STX1_APB")]
pub const SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_1_ADVANCED_PERIPHERAL_BUS: ResetId<
    System,
> = ResetId::new(103);

/// **`JH7110_SYSRST_I2STX1_BCLK`** \[reset-ids\], **104**: the `SYS` domain's reset 104, bit 8 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_I2STX1_BCLK")]
pub const SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_1_BIT_CLOCK: ResetId<System> =
    ResetId::new(104);

/// **`JH7110_SYSRST_TDM_AHB`** \[reset-ids\], **105**: the `SYS` domain's reset 105, bit 9 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_TDM_AHB")]
pub const SYSTEM_RESET_TIME_DIVISION_MULTIPLEXING_ADVANCED_HIGH_PERFORMANCE_BUS: ResetId<System> =
    ResetId::new(105);

/// **`JH7110_SYSRST_TDM_CORE`** \[reset-ids\], **106**: the `SYS` domain's reset 106, bit 10 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_TDM_CORE")]
pub const SYSTEM_RESET_TIME_DIVISION_MULTIPLEXING_CORE: ResetId<System> = ResetId::new(106);

/// **`JH7110_SYSRST_TDM_APB`** \[reset-ids\], **107**: the `SYS` domain's reset 107, bit 11 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_TDM_APB")]
pub const SYSTEM_RESET_TIME_DIVISION_MULTIPLEXING_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(107);

/// **`JH7110_SYSRST_PWM_APB`** \[reset-ids\], **108**: the `SYS` domain's reset 108, bit 12 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_PWM_APB")]
pub const SYSTEM_RESET_PULSE_WIDTH_MODULATION_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(108);

/// **`JH7110_SYSRST_WDT_APB`** \[reset-ids\], **109**: the `SYS` domain's reset 109, bit 13 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_WDT_APB")]
pub const SYSTEM_RESET_WATCHDOG_TIMER_ADVANCED_PERIPHERAL_BUS: ResetId<System> = ResetId::new(109);

/// **`JH7110_SYSRST_WDT_CORE`** \[reset-ids\], **110**: the `SYS` domain's reset 110, bit 14 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_WDT_CORE")]
pub const SYSTEM_RESET_WATCHDOG_TIMER_CORE: ResetId<System> = ResetId::new(110);

/// **`JH7110_SYSRST_CAN0_APB`** \[reset-ids\], **111**: the `SYS` domain's reset 111, bit 15 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CAN0_APB")]
pub const SYSTEM_RESET_CONTROLLER_AREA_NETWORK_0_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(111);

/// **`JH7110_SYSRST_CAN0_CORE`** \[reset-ids\], **112**: the `SYS` domain's reset 112, bit 16 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CAN0_CORE")]
pub const SYSTEM_RESET_CONTROLLER_AREA_NETWORK_0_CORE: ResetId<System> = ResetId::new(112);

/// **`JH7110_SYSRST_CAN0_TIMER`** \[reset-ids\], **113**: the `SYS` domain's reset 113, bit 17 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CAN0_TIMER")]
pub const SYSTEM_RESET_CONTROLLER_AREA_NETWORK_0_TIMER: ResetId<System> = ResetId::new(113);

/// **`JH7110_SYSRST_CAN1_APB`** \[reset-ids\], **114**: the `SYS` domain's reset 114, bit 18 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CAN1_APB")]
pub const SYSTEM_RESET_CONTROLLER_AREA_NETWORK_1_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(114);

/// **`JH7110_SYSRST_CAN1_CORE`** \[reset-ids\], **115**: the `SYS` domain's reset 115, bit 19 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CAN1_CORE")]
pub const SYSTEM_RESET_CONTROLLER_AREA_NETWORK_1_CORE: ResetId<System> = ResetId::new(115);

/// **`JH7110_SYSRST_CAN1_TIMER`** \[reset-ids\], **116**: the `SYS` domain's reset 116, bit 20 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_CAN1_TIMER")]
pub const SYSTEM_RESET_CONTROLLER_AREA_NETWORK_1_TIMER: ResetId<System> = ResetId::new(116);

/// **`JH7110_SYSRST_TIMER_APB`** \[reset-ids\], **117**: the `SYS` domain's reset 117, bit 21 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_TIMER_APB")]
pub const SYSTEM_RESET_TIMER_ADVANCED_PERIPHERAL_BUS: ResetId<System> = ResetId::new(117);

/// **`JH7110_SYSRST_TIMER0`** \[reset-ids\], **118**: the `SYS` domain's reset 118, bit 22 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_TIMER0")]
pub const SYSTEM_RESET_TIMER0: ResetId<System> = ResetId::new(118);

/// **`JH7110_SYSRST_TIMER1`** \[reset-ids\], **119**: the `SYS` domain's reset 119, bit 23 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_TIMER1")]
pub const SYSTEM_RESET_TIMER1: ResetId<System> = ResetId::new(119);

/// **`JH7110_SYSRST_TIMER2`** \[reset-ids\], **120**: the `SYS` domain's reset 120, bit 24 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_TIMER2")]
pub const SYSTEM_RESET_TIMER2: ResetId<System> = ResetId::new(120);

/// **`JH7110_SYSRST_TIMER3`** \[reset-ids\], **121**: the `SYS` domain's reset 121, bit 25 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_TIMER3")]
pub const SYSTEM_RESET_TIMER3: ResetId<System> = ResetId::new(121);

/// **`JH7110_SYSRST_INT_CTRL_APB`** \[reset-ids\], **122**: the `SYS` domain's reset 122, bit 26 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_INT_CTRL_APB")]
pub const SYSTEM_RESET_INTERRUPT_CONTROLLER_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(122);

/// **`JH7110_SYSRST_TEMP_APB`** \[reset-ids\], **123**: the `SYS` domain's reset 123, bit 27 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_TEMP_APB")]
pub const SYSTEM_RESET_TEMPERATURE_SENSOR_ADVANCED_PERIPHERAL_BUS: ResetId<System> =
    ResetId::new(123);

/// **`JH7110_SYSRST_TEMP_CORE`** \[reset-ids\], **124**: the `SYS` domain's reset 124, bit 28 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_TEMP_CORE")]
pub const SYSTEM_RESET_TEMPERATURE_SENSOR_CORE: ResetId<System> = ResetId::new(124);

/// **`JH7110_SYSRST_JTAG_CERTIFICATION`** \[reset-ids\], **125**: the `SYS` domain's reset 125, bit 29 of the word at byte offset `0x304`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_SYSRST_JTAG_CERTIFICATION")]
pub const SYSTEM_RESET_JOINT_TEST_ACTION_GROUP_CERTIFICATION: ResetId<System> = ResetId::new(125);

/// Every reset the `SYSRST` binding names, in binding order, for the test that reads the header.
#[cfg(test)]
pub(crate) const SYSTEM_RESETS: &[(&str, ResetId<System>)] = &[
    ("JH7110_SYSRST_JTAG_APB", SYSTEM_RESET_JOINT_TEST_ACTION_GROUP_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_SYSCON_APB", SYSTEM_RESET_SYSTEM_CONTROLLER_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_IOMUX_APB", SYSTEM_RESET_IO_MULTIPLEXER_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_BUS", SYSTEM_RESET_BUS),
    ("JH7110_SYSRST_DEBUG", SYSTEM_RESET_DEBUG),
    ("JH7110_SYSRST_CORE0", SYSTEM_RESET_CORE0),
    ("JH7110_SYSRST_CORE1", SYSTEM_RESET_CORE1),
    ("JH7110_SYSRST_CORE2", SYSTEM_RESET_CORE2),
    ("JH7110_SYSRST_CORE3", SYSTEM_RESET_CORE3),
    ("JH7110_SYSRST_CORE4", SYSTEM_RESET_CORE4),
    ("JH7110_SYSRST_CORE0_ST", SYSTEM_RESET_CORE0_ST),
    ("JH7110_SYSRST_CORE1_ST", SYSTEM_RESET_CORE1_ST),
    ("JH7110_SYSRST_CORE2_ST", SYSTEM_RESET_CORE2_ST),
    ("JH7110_SYSRST_CORE3_ST", SYSTEM_RESET_CORE3_ST),
    ("JH7110_SYSRST_CORE4_ST", SYSTEM_RESET_CORE4_ST),
    ("JH7110_SYSRST_TRACE0", SYSTEM_RESET_TRACE0),
    ("JH7110_SYSRST_TRACE1", SYSTEM_RESET_TRACE1),
    ("JH7110_SYSRST_TRACE2", SYSTEM_RESET_TRACE2),
    ("JH7110_SYSRST_TRACE3", SYSTEM_RESET_TRACE3),
    ("JH7110_SYSRST_TRACE4", SYSTEM_RESET_TRACE4),
    ("JH7110_SYSRST_TRACE_COM", SYSTEM_RESET_TRACE_COM),
    ("JH7110_SYSRST_GPU_APB", SYSTEM_RESET_GPU_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_GPU_DOMA", SYSTEM_RESET_GPU_DOMA),
    ("JH7110_SYSRST_NOC_BUS_APB", SYSTEM_RESET_NETWORK_ON_CHIP_BUS_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_NOC_BUS_AXICFG0_AXI", SYSTEM_RESET_NETWORK_ON_CHIP_BUS_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSRST_NOC_BUS_CPU_AXI", SYSTEM_RESET_NETWORK_ON_CHIP_BUS_CPU_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSRST_NOC_BUS_DISP_AXI", SYSTEM_RESET_NETWORK_ON_CHIP_BUS_DISPLAY_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSRST_NOC_BUS_GPU_AXI", SYSTEM_RESET_NETWORK_ON_CHIP_BUS_GPU_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSRST_NOC_BUS_ISP_AXI", SYSTEM_RESET_NETWORK_ON_CHIP_BUS_IMAGE_SIGNAL_PROCESSOR_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSRST_NOC_BUS_DDRC", SYSTEM_RESET_NETWORK_ON_CHIP_BUS_DOUBLE_DATA_RATE_CONTROLLER),
    ("JH7110_SYSRST_NOC_BUS_STG_AXI", SYSTEM_RESET_NETWORK_ON_CHIP_BUS_SYSTEM_TOP_GROUP_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSRST_NOC_BUS_VDEC_AXI", SYSTEM_RESET_NETWORK_ON_CHIP_BUS_VIDEO_DECODER_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSRST_NOC_BUS_VENC_AXI", SYSTEM_RESET_NETWORK_ON_CHIP_BUS_VIDEO_ENCODER_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSRST_AXI_CFG1_AHB", SYSTEM_RESET_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_1_ADVANCED_HIGH_PERFORMANCE_BUS),
    ("JH7110_SYSRST_AXI_CFG1_MAIN", SYSTEM_RESET_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_1_MAIN),
    ("JH7110_SYSRST_AXI_CFG0_MAIN", SYSTEM_RESET_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0_MAIN),
    ("JH7110_SYSRST_AXI_CFG0_MAIN_DIV", SYSTEM_RESET_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0_MAIN_DIVIDER),
    ("JH7110_SYSRST_AXI_CFG0_HIFI4", SYSTEM_RESET_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0_HIFI4_DIGITAL_SIGNAL_PROCESSOR),
    ("JH7110_SYSRST_DDR_AXI", SYSTEM_RESET_DOUBLE_DATA_RATE_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSRST_DDR_OSC", SYSTEM_RESET_DOUBLE_DATA_RATE_OSCILLATOR),
    ("JH7110_SYSRST_DDR_APB", SYSTEM_RESET_DOUBLE_DATA_RATE_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_ISP_TOP", SYSTEM_RESET_IMAGE_SIGNAL_PROCESSOR_TOP),
    ("JH7110_SYSRST_ISP_TOP_AXI", SYSTEM_RESET_IMAGE_SIGNAL_PROCESSOR_TOP_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSRST_VOUT_TOP_SRC", SYSTEM_RESET_VIDEO_OUTPUT_TOP_SOURCE),
    ("JH7110_SYSRST_CODAJ12_AXI", SYSTEM_RESET_CODAJ12_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSRST_CODAJ12_CORE", SYSTEM_RESET_CODAJ12_CORE),
    ("JH7110_SYSRST_CODAJ12_APB", SYSTEM_RESET_CODAJ12_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_WAVE511_AXI", SYSTEM_RESET_WAVE511_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSRST_WAVE511_BPU", SYSTEM_RESET_WAVE511_BPU),
    ("JH7110_SYSRST_WAVE511_VCE", SYSTEM_RESET_WAVE511_VCE),
    ("JH7110_SYSRST_WAVE511_APB", SYSTEM_RESET_WAVE511_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_VDEC_JPG", SYSTEM_RESET_VIDEO_DECODER_JPEG),
    ("JH7110_SYSRST_VDEC_MAIN", SYSTEM_RESET_VIDEO_DECODER_MAIN),
    ("JH7110_SYSRST_AXIMEM0_AXI", SYSTEM_RESET_ADVANCED_EXTENSIBLE_INTERFACE_MEMORY_0_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSRST_WAVE420L_AXI", SYSTEM_RESET_WAVE420L_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSRST_WAVE420L_BPU", SYSTEM_RESET_WAVE420L_BPU),
    ("JH7110_SYSRST_WAVE420L_VCE", SYSTEM_RESET_WAVE420L_VCE),
    ("JH7110_SYSRST_WAVE420L_APB", SYSTEM_RESET_WAVE420L_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_AXIMEM1_AXI", SYSTEM_RESET_ADVANCED_EXTENSIBLE_INTERFACE_MEMORY_1_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSRST_AXIMEM2_AXI", SYSTEM_RESET_ADVANCED_EXTENSIBLE_INTERFACE_MEMORY_2_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSRST_INTMEM", SYSTEM_RESET_INTERNAL_MEMORY),
    ("JH7110_SYSRST_QSPI_AHB", SYSTEM_RESET_QUEUED_SERIAL_PERIPHERAL_INTERFACE_ADVANCED_HIGH_PERFORMANCE_BUS),
    ("JH7110_SYSRST_QSPI_APB", SYSTEM_RESET_QUEUED_SERIAL_PERIPHERAL_INTERFACE_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_QSPI_REF", SYSTEM_RESET_QUEUED_SERIAL_PERIPHERAL_INTERFACE_REFERENCE),
    ("JH7110_SYSRST_SDIO0_AHB", SYSTEM_RESET_SD_IO_0_ADVANCED_HIGH_PERFORMANCE_BUS),
    ("JH7110_SYSRST_SDIO1_AHB", SYSTEM_RESET_SD_IO_1_ADVANCED_HIGH_PERFORMANCE_BUS),
    ("JH7110_SYSRST_GMAC1_AXI", SYSTEM_RESET_GMAC1_ADVANCED_EXTENSIBLE_INTERFACE),
    ("JH7110_SYSRST_GMAC1_AHB", SYSTEM_RESET_GMAC1_ADVANCED_HIGH_PERFORMANCE_BUS),
    ("JH7110_SYSRST_MAILBOX_APB", SYSTEM_RESET_MAILBOX_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_SPI0_APB", SYSTEM_RESET_SERIAL_PERIPHERAL_INTERFACE_0_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_SPI1_APB", SYSTEM_RESET_SERIAL_PERIPHERAL_INTERFACE_1_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_SPI2_APB", SYSTEM_RESET_SERIAL_PERIPHERAL_INTERFACE_2_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_SPI3_APB", SYSTEM_RESET_SERIAL_PERIPHERAL_INTERFACE_3_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_SPI4_APB", SYSTEM_RESET_SERIAL_PERIPHERAL_INTERFACE_4_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_SPI5_APB", SYSTEM_RESET_SERIAL_PERIPHERAL_INTERFACE_5_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_SPI6_APB", SYSTEM_RESET_SERIAL_PERIPHERAL_INTERFACE_6_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_I2C0_APB", SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_0_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_I2C1_APB", SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_1_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_I2C2_APB", SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_2_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_I2C3_APB", SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_3_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_I2C4_APB", SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_4_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_I2C5_APB", SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_5_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_I2C6_APB", SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_6_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_UART0_APB", SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_0_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_UART0_CORE", SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_0_CORE),
    ("JH7110_SYSRST_UART1_APB", SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_1_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_UART1_CORE", SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_1_CORE),
    ("JH7110_SYSRST_UART2_APB", SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_2_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_UART2_CORE", SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_2_CORE),
    ("JH7110_SYSRST_UART3_APB", SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_3_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_UART3_CORE", SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_3_CORE),
    ("JH7110_SYSRST_UART4_APB", SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_4_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_UART4_CORE", SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_4_CORE),
    ("JH7110_SYSRST_UART5_APB", SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_5_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_UART5_CORE", SYSTEM_RESET_UNIVERSAL_ASYNCHRONOUS_RECEIVER_TRANSMITTER_5_CORE),
    ("JH7110_SYSRST_SPDIF_APB", SYSTEM_RESET_SONY_PHILIPS_DIGITAL_INTERFACE_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_PWMDAC_APB", SYSTEM_RESET_PULSE_WIDTH_MODULATION_DIGITAL_TO_ANALOG_CONVERTER_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_PDM_DMIC", SYSTEM_RESET_PULSE_DENSITY_MODULATION_DIGITAL_MICROPHONE),
    ("JH7110_SYSRST_PDM_APB", SYSTEM_RESET_PULSE_DENSITY_MODULATION_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_I2SRX_APB", SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_SOUND_RECEIVE_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_I2SRX_BCLK", SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_SOUND_RECEIVE_BIT_CLOCK),
    ("JH7110_SYSRST_I2STX0_APB", SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_0_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_I2STX0_BCLK", SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_0_BIT_CLOCK),
    ("JH7110_SYSRST_I2STX1_APB", SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_1_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_I2STX1_BCLK", SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_SOUND_TRANSMIT_1_BIT_CLOCK),
    ("JH7110_SYSRST_TDM_AHB", SYSTEM_RESET_TIME_DIVISION_MULTIPLEXING_ADVANCED_HIGH_PERFORMANCE_BUS),
    ("JH7110_SYSRST_TDM_CORE", SYSTEM_RESET_TIME_DIVISION_MULTIPLEXING_CORE),
    ("JH7110_SYSRST_TDM_APB", SYSTEM_RESET_TIME_DIVISION_MULTIPLEXING_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_PWM_APB", SYSTEM_RESET_PULSE_WIDTH_MODULATION_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_WDT_APB", SYSTEM_RESET_WATCHDOG_TIMER_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_WDT_CORE", SYSTEM_RESET_WATCHDOG_TIMER_CORE),
    ("JH7110_SYSRST_CAN0_APB", SYSTEM_RESET_CONTROLLER_AREA_NETWORK_0_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_CAN0_CORE", SYSTEM_RESET_CONTROLLER_AREA_NETWORK_0_CORE),
    ("JH7110_SYSRST_CAN0_TIMER", SYSTEM_RESET_CONTROLLER_AREA_NETWORK_0_TIMER),
    ("JH7110_SYSRST_CAN1_APB", SYSTEM_RESET_CONTROLLER_AREA_NETWORK_1_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_CAN1_CORE", SYSTEM_RESET_CONTROLLER_AREA_NETWORK_1_CORE),
    ("JH7110_SYSRST_CAN1_TIMER", SYSTEM_RESET_CONTROLLER_AREA_NETWORK_1_TIMER),
    ("JH7110_SYSRST_TIMER_APB", SYSTEM_RESET_TIMER_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_TIMER0", SYSTEM_RESET_TIMER0),
    ("JH7110_SYSRST_TIMER1", SYSTEM_RESET_TIMER1),
    ("JH7110_SYSRST_TIMER2", SYSTEM_RESET_TIMER2),
    ("JH7110_SYSRST_TIMER3", SYSTEM_RESET_TIMER3),
    ("JH7110_SYSRST_INT_CTRL_APB", SYSTEM_RESET_INTERRUPT_CONTROLLER_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_TEMP_APB", SYSTEM_RESET_TEMPERATURE_SENSOR_ADVANCED_PERIPHERAL_BUS),
    ("JH7110_SYSRST_TEMP_CORE", SYSTEM_RESET_TEMPERATURE_SENSOR_CORE),
    ("JH7110_SYSRST_JTAG_CERTIFICATION", SYSTEM_RESET_JOINT_TEST_ACTION_GROUP_CERTIFICATION),
];

// ===== STGRST =====

/// **`JH7110_STGRST_SYSCON`** \[reset-ids\], **0**: the `STG` domain's reset 0, bit 0 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_SYSCON")]
pub const SYSTEM_TOP_GROUP_RESET_SYSTEM_CONTROLLER: ResetId<SystemTopGroup> = ResetId::new(0);

/// **`JH7110_STGRST_HIFI4_CORE`** \[reset-ids\], **1**: the `STG` domain's reset 1, bit 1 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_HIFI4_CORE")]
pub const SYSTEM_TOP_GROUP_RESET_HIFI4_DIGITAL_SIGNAL_PROCESSOR_CORE: ResetId<SystemTopGroup> =
    ResetId::new(1);

/// **`JH7110_STGRST_HIFI4_AXI`** \[reset-ids\], **2**: the `STG` domain's reset 2, bit 2 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_HIFI4_AXI")]
pub const SYSTEM_TOP_GROUP_RESET_HIFI4_DIGITAL_SIGNAL_PROCESSOR_ADVANCED_EXTENSIBLE_INTERFACE:
    ResetId<SystemTopGroup> = ResetId::new(2);

/// **`JH7110_STGRST_E24_CORE`** \[reset-ids\], **4**: the `STG` domain's reset 4, bit 4 of the word at byte offset `0x74`.
/// E24 is the `SiFive` E24 32-bit RISC-V real-time control CPU core.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_E24_CORE")]
pub const SYSTEM_TOP_GROUP_RESET_E24_CORE: ResetId<SystemTopGroup> = ResetId::new(4);

/// **`JH7110_STGRST_DMA1P_AXI`** \[reset-ids\], **5**: the `STG` domain's reset 5, bit 5 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_DMA1P_AXI")]
pub const SYSTEM_TOP_GROUP_RESET_DIRECT_MEMORY_ACCESS_CONTROLLER_1P_ADVANCED_EXTENSIBLE_INTERFACE: ResetId<
    SystemTopGroup,
> = ResetId::new(5);

/// **`JH7110_STGRST_DMA1P_AHB`** \[reset-ids\], **6**: the `STG` domain's reset 6, bit 6 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_DMA1P_AHB")]
pub const SYSTEM_TOP_GROUP_RESET_DIRECT_MEMORY_ACCESS_CONTROLLER_1P_ADVANCED_HIGH_PERFORMANCE_BUS: ResetId<
    SystemTopGroup,
> = ResetId::new(6);

/// **`JH7110_STGRST_USB0_AXI`** \[reset-ids\], **7**: the `STG` domain's reset 7, bit 7 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_USB0_AXI")]
pub const SYSTEM_TOP_GROUP_RESET_USB_0_ADVANCED_EXTENSIBLE_INTERFACE: ResetId<SystemTopGroup> =
    ResetId::new(7);

/// **`JH7110_STGRST_USB0_APB`** \[reset-ids\], **8**: the `STG` domain's reset 8, bit 8 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_USB0_APB")]
pub const SYSTEM_TOP_GROUP_RESET_USB_0_ADVANCED_PERIPHERAL_BUS: ResetId<SystemTopGroup> =
    ResetId::new(8);

/// **`JH7110_STGRST_USB0_UTMI_APB`** \[reset-ids\], **9**: the `STG` domain's reset 9, bit 9 of the word at byte offset `0x74`.
/// The Universal Serial Bus (USB) 2.0 Transceiver Macrocell Interface reset; the repeated `USB` drops under the `USB_0` prefix.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_USB0_UTMI_APB")]
pub const SYSTEM_TOP_GROUP_RESET_USB_0_TRANSCEIVER_MACROCELL_INTERFACE_ADVANCED_PERIPHERAL_BUS:
    ResetId<SystemTopGroup> = ResetId::new(9);

/// **`JH7110_STGRST_USB0_PWRUP`** \[reset-ids\], **10**: the `STG` domain's reset 10, bit 10 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_USB0_PWRUP")]
pub const SYSTEM_TOP_GROUP_RESET_USB_0_POWER_UP: ResetId<SystemTopGroup> = ResetId::new(10);

/// **`JH7110_STGRST_PCIE0_AXI_MST0`** \[reset-ids\], **11**: the `STG` domain's reset 11, bit 11 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_PCIE0_AXI_MST0")]
pub const SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_0_ADVANCED_EXTENSIBLE_INTERFACE_MANAGER_0: ResetId<
    SystemTopGroup,
> = ResetId::new(11);

/// **`JH7110_STGRST_PCIE0_AXI_SLV0`** \[reset-ids\], **12**: the `STG` domain's reset 12, bit 12 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_PCIE0_AXI_SLV0")]
pub const SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_0_ADVANCED_EXTENSIBLE_INTERFACE_SUBORDINATE_0:
    ResetId<SystemTopGroup> = ResetId::new(12);

/// **`JH7110_STGRST_PCIE0_AXI_SLV`** \[reset-ids\], **13**: the `STG` domain's reset 13, bit 13 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_PCIE0_AXI_SLV")]
pub const SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_0_ADVANCED_EXTENSIBLE_INTERFACE_SUBORDINATE: ResetId<
    SystemTopGroup,
> = ResetId::new(13);

/// **`JH7110_STGRST_PCIE0_BRG`** \[reset-ids\], **14**: the `STG` domain's reset 14, bit 14 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_PCIE0_BRG")]
pub const SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_0_BRIDGE: ResetId<SystemTopGroup> = ResetId::new(14);

/// **`JH7110_STGRST_PCIE0_CORE`** \[reset-ids\], **15**: the `STG` domain's reset 15, bit 15 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_PCIE0_CORE")]
pub const SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_0_CORE: ResetId<SystemTopGroup> = ResetId::new(15);

/// **`JH7110_STGRST_PCIE0_APB`** \[reset-ids\], **16**: the `STG` domain's reset 16, bit 16 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_PCIE0_APB")]
pub const SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_0_ADVANCED_PERIPHERAL_BUS: ResetId<SystemTopGroup> =
    ResetId::new(16);

/// **`JH7110_STGRST_PCIE1_AXI_MST0`** \[reset-ids\], **17**: the `STG` domain's reset 17, bit 17 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_PCIE1_AXI_MST0")]
pub const SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_1_ADVANCED_EXTENSIBLE_INTERFACE_MANAGER_0: ResetId<
    SystemTopGroup,
> = ResetId::new(17);

/// **`JH7110_STGRST_PCIE1_AXI_SLV0`** \[reset-ids\], **18**: the `STG` domain's reset 18, bit 18 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_PCIE1_AXI_SLV0")]
pub const SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_1_ADVANCED_EXTENSIBLE_INTERFACE_SUBORDINATE_0:
    ResetId<SystemTopGroup> = ResetId::new(18);

/// **`JH7110_STGRST_PCIE1_AXI_SLV`** \[reset-ids\], **19**: the `STG` domain's reset 19, bit 19 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_PCIE1_AXI_SLV")]
pub const SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_1_ADVANCED_EXTENSIBLE_INTERFACE_SUBORDINATE: ResetId<
    SystemTopGroup,
> = ResetId::new(19);

/// **`JH7110_STGRST_PCIE1_BRG`** \[reset-ids\], **20**: the `STG` domain's reset 20, bit 20 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_PCIE1_BRG")]
pub const SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_1_BRIDGE: ResetId<SystemTopGroup> = ResetId::new(20);

/// **`JH7110_STGRST_PCIE1_CORE`** \[reset-ids\], **21**: the `STG` domain's reset 21, bit 21 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_PCIE1_CORE")]
pub const SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_1_CORE: ResetId<SystemTopGroup> = ResetId::new(21);

/// **`JH7110_STGRST_PCIE1_APB`** \[reset-ids\], **22**: the `STG` domain's reset 22, bit 22 of the word at byte offset `0x74`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_STGRST_PCIE1_APB")]
pub const SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_1_ADVANCED_PERIPHERAL_BUS: ResetId<SystemTopGroup> =
    ResetId::new(22);

/// Every reset the `STGRST` binding names, in binding order, for the test that reads the header.
#[cfg(test)]
pub(crate) const SYSTEM_TOP_GROUP_RESETS: &[(&str, ResetId<SystemTopGroup>)] = &[
    (
        "JH7110_STGRST_SYSCON",
        SYSTEM_TOP_GROUP_RESET_SYSTEM_CONTROLLER,
    ),
    (
        "JH7110_STGRST_HIFI4_CORE",
        SYSTEM_TOP_GROUP_RESET_HIFI4_DIGITAL_SIGNAL_PROCESSOR_CORE,
    ),
    (
        "JH7110_STGRST_HIFI4_AXI",
        SYSTEM_TOP_GROUP_RESET_HIFI4_DIGITAL_SIGNAL_PROCESSOR_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
    (
        "JH7110_STGRST_SEC_AHB",
        SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS,
    ),
    ("JH7110_STGRST_E24_CORE", SYSTEM_TOP_GROUP_RESET_E24_CORE),
    (
        "JH7110_STGRST_DMA1P_AXI",
        SYSTEM_TOP_GROUP_RESET_DIRECT_MEMORY_ACCESS_CONTROLLER_1P_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
    (
        "JH7110_STGRST_DMA1P_AHB",
        SYSTEM_TOP_GROUP_RESET_DIRECT_MEMORY_ACCESS_CONTROLLER_1P_ADVANCED_HIGH_PERFORMANCE_BUS,
    ),
    (
        "JH7110_STGRST_USB0_AXI",
        SYSTEM_TOP_GROUP_RESET_USB_0_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
    (
        "JH7110_STGRST_USB0_APB",
        SYSTEM_TOP_GROUP_RESET_USB_0_ADVANCED_PERIPHERAL_BUS,
    ),
    (
        "JH7110_STGRST_USB0_UTMI_APB",
        SYSTEM_TOP_GROUP_RESET_USB_0_TRANSCEIVER_MACROCELL_INTERFACE_ADVANCED_PERIPHERAL_BUS,
    ),
    (
        "JH7110_STGRST_USB0_PWRUP",
        SYSTEM_TOP_GROUP_RESET_USB_0_POWER_UP,
    ),
    (
        "JH7110_STGRST_PCIE0_AXI_MST0",
        SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_0_ADVANCED_EXTENSIBLE_INTERFACE_MANAGER_0,
    ),
    (
        "JH7110_STGRST_PCIE0_AXI_SLV0",
        SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_0_ADVANCED_EXTENSIBLE_INTERFACE_SUBORDINATE_0,
    ),
    (
        "JH7110_STGRST_PCIE0_AXI_SLV",
        SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_0_ADVANCED_EXTENSIBLE_INTERFACE_SUBORDINATE,
    ),
    (
        "JH7110_STGRST_PCIE0_BRG",
        SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_0_BRIDGE,
    ),
    (
        "JH7110_STGRST_PCIE0_CORE",
        SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_0_CORE,
    ),
    (
        "JH7110_STGRST_PCIE0_APB",
        SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_0_ADVANCED_PERIPHERAL_BUS,
    ),
    (
        "JH7110_STGRST_PCIE1_AXI_MST0",
        SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_1_ADVANCED_EXTENSIBLE_INTERFACE_MANAGER_0,
    ),
    (
        "JH7110_STGRST_PCIE1_AXI_SLV0",
        SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_1_ADVANCED_EXTENSIBLE_INTERFACE_SUBORDINATE_0,
    ),
    (
        "JH7110_STGRST_PCIE1_AXI_SLV",
        SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_1_ADVANCED_EXTENSIBLE_INTERFACE_SUBORDINATE,
    ),
    (
        "JH7110_STGRST_PCIE1_BRG",
        SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_1_BRIDGE,
    ),
    (
        "JH7110_STGRST_PCIE1_CORE",
        SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_1_CORE,
    ),
    (
        "JH7110_STGRST_PCIE1_APB",
        SYSTEM_TOP_GROUP_RESET_PCI_EXPRESS_1_ADVANCED_PERIPHERAL_BUS,
    ),
];

// ===== AONRST =====

/// **`JH7110_AONRST_IOMUX`** \[reset-ids\], **2**: the `AON` domain's reset 2, bit 2 of the word at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_AONRST_IOMUX")]
pub const ALWAYS_ON_RESET_IO_MULTIPLEXER: ResetId<AlwaysOn> = ResetId::new(2);

/// **`JH7110_AONRST_PMU_APB`** \[reset-ids\], **3**: the `AON` domain's reset 3, bit 3 of the word at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_AONRST_PMU_APB")]
pub const ALWAYS_ON_RESET_POWER_MANAGEMENT_UNIT_ADVANCED_PERIPHERAL_BUS: ResetId<AlwaysOn> =
    ResetId::new(3);

/// **`JH7110_AONRST_PMU_WKUP`** \[reset-ids\], **4**: the `AON` domain's reset 4, bit 4 of the word at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_AONRST_PMU_WKUP")]
pub const ALWAYS_ON_RESET_POWER_MANAGEMENT_UNIT_WAKE_UP: ResetId<AlwaysOn> = ResetId::new(4);

/// **`JH7110_AONRST_RTC_APB`** \[reset-ids\], **5**: the `AON` domain's reset 5, bit 5 of the word at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_AONRST_RTC_APB")]
pub const ALWAYS_ON_RESET_REAL_TIME_CLOCK_ADVANCED_PERIPHERAL_BUS: ResetId<AlwaysOn> =
    ResetId::new(5);

/// **`JH7110_AONRST_RTC_CAL`** \[reset-ids\], **6**: the `AON` domain's reset 6, bit 6 of the word at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_AONRST_RTC_CAL")]
pub const ALWAYS_ON_RESET_REAL_TIME_CLOCK_CALIBRATION: ResetId<AlwaysOn> = ResetId::new(6);

/// **`JH7110_AONRST_RTC_32K`** \[reset-ids\], **7**: the `AON` domain's reset 7, bit 7 of the word at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_AONRST_RTC_32K")]
pub const ALWAYS_ON_RESET_REAL_TIME_CLOCK_32_KILOHERTZ: ResetId<AlwaysOn> = ResetId::new(7);

/// Every reset the `AONRST` binding names, in binding order, for the test that reads the header.
#[cfg(test)]
pub(crate) const ALWAYS_ON_RESETS: &[(&str, ResetId<AlwaysOn>)] = &[
    (
        "JH7110_AONRST_GMAC0_AXI",
        ALWAYS_ON_RESET_GMAC0_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
    (
        "JH7110_AONRST_GMAC0_AHB",
        ALWAYS_ON_RESET_GMAC0_ADVANCED_HIGH_PERFORMANCE_BUS,
    ),
    ("JH7110_AONRST_IOMUX", ALWAYS_ON_RESET_IO_MULTIPLEXER),
    (
        "JH7110_AONRST_PMU_APB",
        ALWAYS_ON_RESET_POWER_MANAGEMENT_UNIT_ADVANCED_PERIPHERAL_BUS,
    ),
    (
        "JH7110_AONRST_PMU_WKUP",
        ALWAYS_ON_RESET_POWER_MANAGEMENT_UNIT_WAKE_UP,
    ),
    (
        "JH7110_AONRST_RTC_APB",
        ALWAYS_ON_RESET_REAL_TIME_CLOCK_ADVANCED_PERIPHERAL_BUS,
    ),
    (
        "JH7110_AONRST_RTC_CAL",
        ALWAYS_ON_RESET_REAL_TIME_CLOCK_CALIBRATION,
    ),
    (
        "JH7110_AONRST_RTC_32K",
        ALWAYS_ON_RESET_REAL_TIME_CLOCK_32_KILOHERTZ,
    ),
];
