//! **The image signal processing (ISP) and video output (VOUT) domains**: their marker types,
//! register counts, every clock and reset the upstream bindings name, and a bring-up plan for one
//! block in each.
//!
//! These are the two domains a camera pipeline and a display need, and neither answers a register
//! until its power domain and its parent clocks in [`SYSTEM`] are on. Each domain's own constant
//! documents both, and the two system plans named here take the parent steps.

use crate::*;

/// **The image signal processing (ISP) domain, as a type.** It marks a
/// [`ClockId`], [`ResetId`], [`Step`], [`Plan`], [`Domain`], [`RegisterWindow`] or
/// [`WindowLocation`] as belonging to [`IMAGE_SIGNAL_PROCESSING`].
#[doc(alias = "isp")]
#[doc(alias = "ISP")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ImageSignalProcessing {}

/// **The video output (VOUT) domain, as a type.** It marks what belongs to [`VIDEO_OUTPUT`].
#[doc(alias = "vout")]
#[doc(alias = "VOUT")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum VideoOutput {}

/// **The ISP domain**, the `ispcrg` controller of the camera pipeline.
///
/// Offsets from Linux's `jh7110_isp_info` (\[linux-jh7110-reset\]: the assert selector at `0x38`,
/// the status at `0x3c`); the counts from the bindings' `JH7110_ISPRST_END` (12, \[isp-reset-ids\])
/// and `JH7110_ISPCLK_END` (14, \[isp-clock-ids\]).
///
/// **The domain is unreachable until two things outside it are on.** The power controller
/// (`starfive,jh7110-pmu` at `0x1703_0000`) must have turned on the `JH7110_PD_ISP` domain (5,
/// \[isp-pmu-ids\]): Linux's `jh71xx-pmu.c` writes bit 5 of `SW_TURN_ON_POWER` (`0x0c`) and then
/// the two enable bytes at `0x44` (\[linux-jh7110-pmu\]). Its parent clocks and resets are in
/// [`SYSTEM`]: clocks `JH7110_SYSCLK_ISP_TOP_CORE` (51), `JH7110_SYSCLK_ISP_TOP_AXI` (52) and
/// `JH7110_SYSCLK_NOC_BUS_ISP_AXI` (53), then resets `JH7110_SYSRST_ISP_TOP` (41),
/// `JH7110_SYSRST_ISP_TOP_AXI` (42) and `JH7110_SYSRST_NOC_BUS_ISP_AXI` (28). Walk
/// [`IMAGE_SIGNAL_PROCESSING_SYSTEM_BRING_UP`] before any step of this domain.
#[doc(alias = "isp")]
pub const IMAGE_SIGNAL_PROCESSING: Domain<ImageSignalProcessing> = Domain::new(0x38, 0x3c, 12, 14);

/// The ISP domain's window, `0x1981_0000`, size `0x1_0000`: the upstream tree's `ispcrg` node and
/// the vendor `clkisp` and `rstgen` windows (\[linux-jh7110-dtsi\], \[vendor-dts\]).
pub const IMAGE_SIGNAL_PROCESSING_BASE_PHYSICAL_ADDRESS: u64 = 0x1981_0000;

/// The ISP window's size, `0x10000` in every tree that names it.
pub const IMAGE_SIGNAL_PROCESSING_SIZE_BYTES: u64 = 0x1_0000;

/// **The VOUT domain**, the `voutcrg` controller of the display, High-Definition Multimedia Interface (HDMI) and
/// MIPI (mobile industry processor interface) Display Serial Interface (DSI) outputs.
///
/// Offsets from Linux's `jh7110_vout_info` (\[linux-jh7110-reset\]: the assert selector at `0x48`,
/// the status at `0x4c`); the counts from the bindings' `JH7110_VOUTRST_END` (12,
/// \[isp-reset-ids\]) and `JH7110_VOUTCLK_END` (18, \[isp-clock-ids\]).
///
/// **The domain is unreachable until two things outside it are on.** The power controller
/// (`starfive,jh7110-pmu` at `0x1703_0000`) must have turned on the `JH7110_PD_VOUT` domain (4):
/// bit 4 of `SW_TURN_ON_POWER` (`0x0c`), then the two enable bytes at `0x44`
/// (\[linux-jh7110-pmu\]). Its parent clocks and resets are in [`SYSTEM`]: clocks
/// `JH7110_SYSCLK_VOUT_SRC` (58), `JH7110_SYSCLK_NOC_BUS_DISP_AXI` (60),
/// `JH7110_SYSCLK_VOUT_TOP_AHB` (61), `JH7110_SYSCLK_VOUT_TOP_AXI` (62),
/// `JH7110_SYSCLK_VOUT_TOP_HDMITX0_MCLK` (63) and `JH7110_SYSCLK_I2STX0_BCLK` (165), then resets
/// `JH7110_SYSRST_NOC_BUS_DISP_AXI` (26) and `JH7110_SYSRST_VOUT_TOP_SRC` (43). Walk
/// [`VIDEO_OUTPUT_SYSTEM_BRING_UP`] before any step of this domain.
#[doc(alias = "vout")]
pub const VIDEO_OUTPUT: Domain<VideoOutput> = Domain::new(0x48, 0x4c, 12, 18);

/// The VOUT domain's window, `0x295c_0000`, size `0x1_0000`: the upstream tree's `voutcrg` node
/// and the vendor `clkvout` and `rstgen` windows (\[linux-jh7110-dtsi\], \[vendor-dts\]).
pub const VIDEO_OUTPUT_BASE_PHYSICAL_ADDRESS: u64 = 0x295c_0000;

/// The VOUT window's size, `0x10000` in every tree that names it.
pub const VIDEO_OUTPUT_SIZE_BYTES: u64 = 0x1_0000;

// ===== The ISP domain's clocks =====
//
// Every constant is one number of the upstream binding's `JH7110_ISPCLK_*` list, at one word of
// the domain: clock index times four.

/// **`JH7110_ISPCLK_DOM4_APB_FUNC`** \[isp-clock-ids\], **0**: the domain's word `0x00`, the
/// divider of domain 4's advanced peripheral bus (APB) function.
#[doc(alias = "JH7110_ISPCLK_DOM4_APB_FUNC")]
pub const ISPCLK_DOM4_APB_FUNC: ClockId<ImageSignalProcessing> = ClockId::new(0);
/// **`JH7110_ISPCLK_MIPI_RECEIVE_0_PIXEL`** \[isp-clock-ids\], **1**: word `0x04`, the mobile industry
/// processor interface (MIPI) receive pixel clock, the parent of the pixel interfaces.
#[doc(alias = "JH7110_ISPCLK_MIPI_RECEIVE_0_PIXEL")]
pub const ISPCLK_MIPI_RECEIVE_0_PIXEL: ClockId<ImageSignalProcessing> = ClockId::new(1);
/// **`JH7110_ISPCLK_DVP_INV`** \[isp-clock-ids\], **2**: word `0x08`, the inverted digital video
/// port (DVP) clock.
#[doc(alias = "JH7110_ISPCLK_DVP_INV")]
pub const ISPCLK_DVP_INV: ClockId<ImageSignalProcessing> = ClockId::new(2);
/// **`JH7110_ISPCLK_M31DPHY_CFG_IN`** \[isp-clock-ids\], **3**: word `0x0c`, the M31 D-PHY's
/// configuration input.
#[doc(alias = "JH7110_ISPCLK_M31DPHY_CFG_IN")]
pub const ISPCLK_M31DPHY_CFG_IN: ClockId<ImageSignalProcessing> = ClockId::new(3);
/// **`JH7110_ISPCLK_M31DPHY_REF_IN`** \[isp-clock-ids\], **4**: word `0x10`, the M31 D-PHY's
/// reference input.
#[doc(alias = "JH7110_ISPCLK_M31DPHY_REF_IN")]
pub const ISPCLK_M31DPHY_REF_IN: ClockId<ImageSignalProcessing> = ClockId::new(4);
/// **`JH7110_ISPCLK_M31DPHY_TRANSMIT_ESC_LAN0`** \[isp-clock-ids\], **5**: word `0x14`, the M31 D-PHY's
/// transmit escape clock of lane 0.
#[doc(alias = "JH7110_ISPCLK_M31DPHY_TRANSMIT_ESC_LAN0")]
pub const ISPCLK_M31DPHY_TRANSMIT_ESC_LAN0: ClockId<ImageSignalProcessing> = ClockId::new(5);
/// **`JH7110_ISPCLK_VIN_APB`** \[isp-clock-ids\], **6**: word `0x18`, the video input's APB gate.
#[doc(alias = "JH7110_ISPCLK_VIN_APB")]
pub const ISPCLK_VIN_APB: ClockId<ImageSignalProcessing> = ClockId::new(6);
/// **`JH7110_ISPCLK_VIN_SYS`** \[isp-clock-ids\], **7**: word `0x1c`, the video input's system
/// clock, the Camera Serial Interface (CSI) receiver's `sys_clk`.
#[doc(alias = "JH7110_ISPCLK_VIN_SYS")]
pub const ISPCLK_VIN_SYS: ClockId<ImageSignalProcessing> = ClockId::new(7);
/// **`JH7110_ISPCLK_VIN_PIXEL_IF0`** \[isp-clock-ids\], **8**: word `0x20`, pixel interface 0.
#[doc(alias = "JH7110_ISPCLK_VIN_PIXEL_IF0")]
pub const ISPCLK_VIN_PIXEL_IF0: ClockId<ImageSignalProcessing> = ClockId::new(8);
/// **`JH7110_ISPCLK_VIN_PIXEL_IF1`** \[isp-clock-ids\], **9**: word `0x24`, pixel interface 1.
#[doc(alias = "JH7110_ISPCLK_VIN_PIXEL_IF1")]
pub const ISPCLK_VIN_PIXEL_IF1: ClockId<ImageSignalProcessing> = ClockId::new(9);
/// **`JH7110_ISPCLK_VIN_PIXEL_IF2`** \[isp-clock-ids\], **10**: word `0x28`, pixel interface 2.
#[doc(alias = "JH7110_ISPCLK_VIN_PIXEL_IF2")]
pub const ISPCLK_VIN_PIXEL_IF2: ClockId<ImageSignalProcessing> = ClockId::new(10);
/// **`JH7110_ISPCLK_VIN_PIXEL_IF3`** \[isp-clock-ids\], **11**: word `0x2c`, pixel interface 3.
#[doc(alias = "JH7110_ISPCLK_VIN_PIXEL_IF3")]
pub const ISPCLK_VIN_PIXEL_IF3: ClockId<ImageSignalProcessing> = ClockId::new(11);
/// **`JH7110_ISPCLK_VIN_P_AXI_WR`** \[isp-clock-ids\], **12**: word `0x30`, the video input's
/// peripheral advanced extensible interface write clock.
#[doc(alias = "JH7110_ISPCLK_VIN_P_AXI_WR")]
pub const ISPCLK_VIN_P_AXI_WR: ClockId<ImageSignalProcessing> = ClockId::new(12);
/// **`JH7110_ISPCLK_ISPV2_TOP_WRAPPER_C`** \[isp-clock-ids\], **13**: word `0x34`, the ISP version
/// 2 top wrapper's core clock.
#[doc(alias = "JH7110_ISPCLK_ISPV2_TOP_WRAPPER_C")]
pub const ISPCLK_ISPV2_TOP_WRAPPER_C: ClockId<ImageSignalProcessing> = ClockId::new(13);

// ===== The ISP domain's resets =====

/// **`JH7110_ISPRST_ISPV2_TOP_WRAPPER_P`** \[isp-reset-ids\], **0**: bit 0 of the assert word at
/// `0x38`, watched at `0x3c`.
#[doc(alias = "JH7110_ISPRST_ISPV2_TOP_WRAPPER_P")]
pub const ISPRST_ISPV2_TOP_WRAPPER_P: ResetId<ImageSignalProcessing> = ResetId::new(0);
/// **`JH7110_ISPRST_ISPV2_TOP_WRAPPER_C`** \[isp-reset-ids\], **1**: bit 1.
#[doc(alias = "JH7110_ISPRST_ISPV2_TOP_WRAPPER_C")]
pub const ISPRST_ISPV2_TOP_WRAPPER_C: ResetId<ImageSignalProcessing> = ResetId::new(1);
/// **`JH7110_ISPRST_M31DPHY_HW`** \[isp-reset-ids\], **2**: bit 2.
#[doc(alias = "JH7110_ISPRST_M31DPHY_HW")]
pub const ISPRST_M31DPHY_HW: ResetId<ImageSignalProcessing> = ResetId::new(2);
/// **`JH7110_ISPRST_M31DPHY_B09_AON`** \[isp-reset-ids\], **3**: bit 3.
#[doc(alias = "JH7110_ISPRST_M31DPHY_B09_AON")]
pub const ISPRST_M31DPHY_B09_AON: ResetId<ImageSignalProcessing> = ResetId::new(3);
/// **`JH7110_ISPRST_VIN_APB`** \[isp-reset-ids\], **4**: bit 4, the video input's APB reset.
#[doc(alias = "JH7110_ISPRST_VIN_APB")]
pub const ISPRST_VIN_APB: ResetId<ImageSignalProcessing> = ResetId::new(4);
/// **`JH7110_ISPRST_VIN_PIXEL_IF0`** \[isp-reset-ids\], **5**: bit 5.
#[doc(alias = "JH7110_ISPRST_VIN_PIXEL_IF0")]
pub const ISPRST_VIN_PIXEL_IF0: ResetId<ImageSignalProcessing> = ResetId::new(5);
/// **`JH7110_ISPRST_VIN_PIXEL_IF1`** \[isp-reset-ids\], **6**: bit 6.
#[doc(alias = "JH7110_ISPRST_VIN_PIXEL_IF1")]
pub const ISPRST_VIN_PIXEL_IF1: ResetId<ImageSignalProcessing> = ResetId::new(6);
/// **`JH7110_ISPRST_VIN_PIXEL_IF2`** \[isp-reset-ids\], **7**: bit 7.
#[doc(alias = "JH7110_ISPRST_VIN_PIXEL_IF2")]
pub const ISPRST_VIN_PIXEL_IF2: ResetId<ImageSignalProcessing> = ResetId::new(7);
/// **`JH7110_ISPRST_VIN_PIXEL_IF3`** \[isp-reset-ids\], **8**: bit 8.
#[doc(alias = "JH7110_ISPRST_VIN_PIXEL_IF3")]
pub const ISPRST_VIN_PIXEL_IF3: ResetId<ImageSignalProcessing> = ResetId::new(8);
/// **`JH7110_ISPRST_VIN_SYS`** \[isp-reset-ids\], **9**: bit 9, the video input's system reset.
#[doc(alias = "JH7110_ISPRST_VIN_SYS")]
pub const ISPRST_VIN_SYS: ResetId<ImageSignalProcessing> = ResetId::new(9);
/// **`JH7110_ISPRST_VIN_P_AXI_RD`** \[isp-reset-ids\], **10**: bit 10.
#[doc(alias = "JH7110_ISPRST_VIN_P_AXI_RD")]
pub const ISPRST_VIN_P_AXI_RD: ResetId<ImageSignalProcessing> = ResetId::new(10);
/// **`JH7110_ISPRST_VIN_P_AXI_WR`** \[isp-reset-ids\], **11**: bit 11.
#[doc(alias = "JH7110_ISPRST_VIN_P_AXI_WR")]
pub const ISPRST_VIN_P_AXI_WR: ResetId<ImageSignalProcessing> = ResetId::new(11);

// ===== The VOUT domain's clocks =====

/// **`JH7110_VOUTCLK_APB`** \[isp-clock-ids\], **0**: the domain's word `0x00`, the APB divider
/// off `vout_top_ahb`.
#[doc(alias = "JH7110_VOUTCLK_APB")]
pub const VOUTCLK_APB: ClockId<VideoOutput> = ClockId::new(0);
/// **`JH7110_VOUTCLK_DC8200_PIX`** \[isp-clock-ids\], **1**: word `0x04`, the DC8200 pixel
/// divider, the parent of the two pixel multiplexers.
#[doc(alias = "JH7110_VOUTCLK_DC8200_PIX")]
pub const VOUTCLK_DC8200_PIX: ClockId<VideoOutput> = ClockId::new(1);
/// **`JH7110_VOUTCLK_DSI_SYS`** \[isp-clock-ids\], **2**: word `0x08`, the display serial
/// interface (DSI) system divider.
#[doc(alias = "JH7110_VOUTCLK_DSI_SYS")]
pub const VOUTCLK_DSI_SYS: ClockId<VideoOutput> = ClockId::new(2);
/// **`JH7110_VOUTCLK_TRANSMIT_ESC`** \[isp-clock-ids\], **3**: word `0x0c`, the transmit escape divider.
#[doc(alias = "JH7110_VOUTCLK_TRANSMIT_ESC")]
pub const VOUTCLK_TRANSMIT_ESC: ClockId<VideoOutput> = ClockId::new(3);
/// **`JH7110_VOUTCLK_DC8200_AXI`** \[isp-clock-ids\], **4**: word `0x10`, the DC8200's advanced
/// extensible interface gate.
#[doc(alias = "JH7110_VOUTCLK_DC8200_AXI")]
pub const VOUTCLK_DC8200_AXI: ClockId<VideoOutput> = ClockId::new(4);
/// **`JH7110_VOUTCLK_DC8200_CORE`** \[isp-clock-ids\], **5**: word `0x14`, the DC8200's core gate.
#[doc(alias = "JH7110_VOUTCLK_DC8200_CORE")]
pub const VOUTCLK_DC8200_CORE: ClockId<VideoOutput> = ClockId::new(5);
/// **`JH7110_VOUTCLK_DC8200_AHB`** \[isp-clock-ids\], **6**: word `0x18`, the DC8200's advanced
/// advanced high performance bus gate.
#[doc(alias = "JH7110_VOUTCLK_DC8200_AHB")]
pub const VOUTCLK_DC8200_AHB: ClockId<VideoOutput> = ClockId::new(6);
/// **`JH7110_VOUTCLK_DC8200_PIX0`** \[isp-clock-ids\], **7**: word `0x1c`, the DC8200's first
/// pixel multiplexer.
#[doc(alias = "JH7110_VOUTCLK_DC8200_PIX0")]
pub const VOUTCLK_DC8200_PIX0: ClockId<VideoOutput> = ClockId::new(7);
/// **`JH7110_VOUTCLK_DC8200_PIX1`** \[isp-clock-ids\], **8**: word `0x20`, the DC8200's second
/// pixel multiplexer.
#[doc(alias = "JH7110_VOUTCLK_DC8200_PIX1")]
pub const VOUTCLK_DC8200_PIX1: ClockId<VideoOutput> = ClockId::new(8);
/// **`JH7110_VOUTCLK_DOM_VOUT_TOP_LCD`** \[isp-clock-ids\], **9**: word `0x24`, the top level's
/// liquid crystal display (LCD) multiplexer.
#[doc(alias = "JH7110_VOUTCLK_DOM_VOUT_TOP_LCD")]
pub const VOUTCLK_DOM_VOUT_TOP_LCD: ClockId<VideoOutput> = ClockId::new(9);
/// **`JH7110_VOUTCLK_DSITX_APB`** \[isp-clock-ids\], **10**: word `0x28`, DSI transmit's APB gate.
#[doc(alias = "JH7110_VOUTCLK_DSITX_APB")]
pub const VOUTCLK_DSITX_APB: ClockId<VideoOutput> = ClockId::new(10);
/// **`JH7110_VOUTCLK_DSITX_SYS`** \[isp-clock-ids\], **11**: word `0x2c`, DSI transmit's system
/// gate.
#[doc(alias = "JH7110_VOUTCLK_DSITX_SYS")]
pub const VOUTCLK_DSITX_SYS: ClockId<VideoOutput> = ClockId::new(11);
/// **`JH7110_VOUTCLK_DSITX_DPI`** \[isp-clock-ids\], **12**: word `0x30`, DSI transmit's display
/// pixel interface (DPI) multiplexer.
#[doc(alias = "JH7110_VOUTCLK_DSITX_DPI")]
pub const VOUTCLK_DSITX_DPI: ClockId<VideoOutput> = ClockId::new(12);
/// **`JH7110_VOUTCLK_DSITX_TXESC`** \[isp-clock-ids\], **13**: word `0x34`, DSI transmit's escape
/// gate.
#[doc(alias = "JH7110_VOUTCLK_DSITX_TXESC")]
pub const VOUTCLK_DSITX_TXESC: ClockId<VideoOutput> = ClockId::new(13);
/// **`JH7110_VOUTCLK_MIPITX_DPHY_TXESC`** \[isp-clock-ids\], **14**: word `0x38`, the MIPI
/// transmit D-PHY's escape gate.
#[doc(alias = "JH7110_VOUTCLK_MIPITX_DPHY_TXESC")]
pub const VOUTCLK_MIPITX_DPHY_TXESC: ClockId<VideoOutput> = ClockId::new(14);
/// **`JH7110_VOUTCLK_HDMI_TRANSMIT_MCLK`** \[isp-clock-ids\], **15**: word `0x3c`, HDMI transmit's
/// master clock gate.
#[doc(alias = "JH7110_VOUTCLK_HDMI_TRANSMIT_MCLK")]
pub const VOUTCLK_HDMI_TRANSMIT_MCLK: ClockId<VideoOutput> = ClockId::new(15);
/// **`JH7110_VOUTCLK_HDMI_TRANSMIT_BCLK`** \[isp-clock-ids\], **16**: word `0x40`, HDMI transmit's bit
/// clock gate.
#[doc(alias = "JH7110_VOUTCLK_HDMI_TRANSMIT_BCLK")]
pub const VOUTCLK_HDMI_TRANSMIT_BCLK: ClockId<VideoOutput> = ClockId::new(16);
/// **`JH7110_VOUTCLK_HDMI_TRANSMIT_SYS`** \[isp-clock-ids\], **17**: word `0x44`, HDMI transmit's system
/// gate.
#[doc(alias = "JH7110_VOUTCLK_HDMI_TRANSMIT_SYS")]
pub const VOUTCLK_HDMI_TRANSMIT_SYS: ClockId<VideoOutput> = ClockId::new(17);

// ===== The VOUT domain's resets =====

/// **`JH7110_VOUTRST_DC8200_AXI`** \[isp-reset-ids\], **0**: bit 0 of the assert word at `0x48`,
/// watched at `0x4c`.
#[doc(alias = "JH7110_VOUTRST_DC8200_AXI")]
pub const VOUTRST_DC8200_AXI: ResetId<VideoOutput> = ResetId::new(0);
/// **`JH7110_VOUTRST_DC8200_AHB`** \[isp-reset-ids\], **1**: bit 1.
#[doc(alias = "JH7110_VOUTRST_DC8200_AHB")]
pub const VOUTRST_DC8200_AHB: ResetId<VideoOutput> = ResetId::new(1);
/// **`JH7110_VOUTRST_DC8200_CORE`** \[isp-reset-ids\], **2**: bit 2.
#[doc(alias = "JH7110_VOUTRST_DC8200_CORE")]
pub const VOUTRST_DC8200_CORE: ResetId<VideoOutput> = ResetId::new(2);
/// **`JH7110_VOUTRST_DSITX_DPI`** \[isp-reset-ids\], **3**: bit 3.
#[doc(alias = "JH7110_VOUTRST_DSITX_DPI")]
pub const VOUTRST_DSITX_DPI: ResetId<VideoOutput> = ResetId::new(3);
/// **`JH7110_VOUTRST_DSITX_APB`** \[isp-reset-ids\], **4**: bit 4.
#[doc(alias = "JH7110_VOUTRST_DSITX_APB")]
pub const VOUTRST_DSITX_APB: ResetId<VideoOutput> = ResetId::new(4);
/// **`JH7110_VOUTRST_DSITX_RXESC`** \[isp-reset-ids\], **5**: bit 5.
#[doc(alias = "JH7110_VOUTRST_DSITX_RXESC")]
pub const VOUTRST_DSITX_RXESC: ResetId<VideoOutput> = ResetId::new(5);
/// **`JH7110_VOUTRST_DSITX_SYS`** \[isp-reset-ids\], **6**: bit 6.
#[doc(alias = "JH7110_VOUTRST_DSITX_SYS")]
pub const VOUTRST_DSITX_SYS: ResetId<VideoOutput> = ResetId::new(6);
/// **`JH7110_VOUTRST_DSITX_TXBYTEHS`** \[isp-reset-ids\], **7**: bit 7.
#[doc(alias = "JH7110_VOUTRST_DSITX_TXBYTEHS")]
pub const VOUTRST_DSITX_TXBYTEHS: ResetId<VideoOutput> = ResetId::new(7);
/// **`JH7110_VOUTRST_DSITX_TXESC`** \[isp-reset-ids\], **8**: bit 8.
#[doc(alias = "JH7110_VOUTRST_DSITX_TXESC")]
pub const VOUTRST_DSITX_TXESC: ResetId<VideoOutput> = ResetId::new(8);
/// **`JH7110_VOUTRST_HDMI_TRANSMIT_HDMI`** \[isp-reset-ids\], **9**: bit 9.
#[doc(alias = "JH7110_VOUTRST_HDMI_TRANSMIT_HDMI")]
pub const VOUTRST_HDMI_TRANSMIT_HDMI: ResetId<VideoOutput> = ResetId::new(9);
/// **`JH7110_VOUTRST_MIPITX_DPHY_SYS`** \[isp-reset-ids\], **10**: bit 10.
#[doc(alias = "JH7110_VOUTRST_MIPITX_DPHY_SYS")]
pub const VOUTRST_MIPITX_DPHY_SYS: ResetId<VideoOutput> = ResetId::new(10);
/// **`JH7110_VOUTRST_MIPITX_DPHY_TXBYTEHS`** \[isp-reset-ids\], **11**: bit 11.
#[doc(alias = "JH7110_VOUTRST_MIPITX_DPHY_TXBYTEHS")]
pub const VOUTRST_MIPITX_DPHY_TXBYTEHS: ResetId<VideoOutput> = ResetId::new(11);

// ===== The parent clocks and resets in SYS =====
//
// These are the upstream bindings' numbers of the SYS lines each controller's node names, the
// same lines Linux's ISP and VOUT clock drivers ask their parent device for. They are private
// because this module names them only to build the two system plans; the SYS domain's own names
// belong to the names round.

const SYSCLK_ISP_TOP_CORE: ClockId<System> = ClockId::new(51);
const SYSCLK_ISP_TOP_AXI: ClockId<System> = ClockId::new(52);
const SYSCLK_NOC_BUS_ISP_AXI: ClockId<System> = ClockId::new(53);
const SYSRST_ISP_TOP: ResetId<System> = ResetId::new(41);
const SYSRST_ISP_TOP_AXI: ResetId<System> = ResetId::new(42);
const SYSRST_NOC_BUS_ISP_AXI: ResetId<System> = ResetId::new(28);

const SYSCLK_VOUT_SRC: ClockId<System> = ClockId::new(58);
const SYSCLK_NOC_BUS_DISP_AXI: ClockId<System> = ClockId::new(60);
const SYSCLK_VOUT_TOP_AHB: ClockId<System> = ClockId::new(61);
const SYSCLK_VOUT_TOP_AXI: ClockId<System> = ClockId::new(62);
const SYSCLK_VOUT_TOP_HDMITX0_MCLK: ClockId<System> = ClockId::new(63);
const SYSCLK_I2STX0_BCLK: ClockId<System> = ClockId::new(165);
const SYSRST_NOC_BUS_DISP_AXI: ResetId<System> = ResetId::new(26);
const SYSRST_VOUT_TOP_SRC: ResetId<System> = ResetId::new(43);

/// **What the ISP controller needs from the SYS domain before its window answers**: the three
/// clocks and three resets the upstream `ispcrg` node names (\[linux-jh7110-dtsi\]), clocks first.
/// Linux's ISP clock driver enables its two top clocks and deasserts all three resets before it
/// registers a clock (\[linux-jh7110-isp\]). This plan is the parent half; walk
/// [`MIPI_CSI_RECEIVER_BRING_UP`] after it, once the PMU's `JH7110_PD_ISP` domain is on.
#[doc(alias = "ispcrg")]
pub const IMAGE_SIGNAL_PROCESSING_SYSTEM_BRING_UP: Plan<'static, System> = Plan::new(&[
    Step::EnableClock(SYSCLK_ISP_TOP_CORE),
    Step::EnableClock(SYSCLK_ISP_TOP_AXI),
    Step::EnableClock(SYSCLK_NOC_BUS_ISP_AXI),
    Step::DeassertReset(SYSRST_ISP_TOP),
    Step::DeassertReset(SYSRST_ISP_TOP_AXI),
    Step::DeassertReset(SYSRST_NOC_BUS_ISP_AXI),
]);

/// **What the VOUT controller needs from the SYS domain before its window answers**: the clocks
/// and resets the upstream `voutcrg` node names, and the display controller's network-on-chip
/// (NOC) port, which the vendor `dc8200` node names (\[linux-jh7110-dtsi\], \[vendor-dts\]),
/// clocks first. The NOC port is `JH7110_SYSCLK_NOC_BUS_DISP_AXI` (60) and
/// `JH7110_SYSRST_NOC_BUS_DISP_AXI` (26); the rest are the VOUT controller's own parents. Walk
/// [`DISPLAY_CONTROLLER_BRING_UP`] after it, once the PMU's `JH7110_PD_VOUT` domain is on.
#[doc(alias = "voutcrg")]
pub const VIDEO_OUTPUT_SYSTEM_BRING_UP: Plan<'static, System> = Plan::new(&[
    Step::EnableClock(SYSCLK_VOUT_SRC),
    Step::EnableClock(SYSCLK_NOC_BUS_DISP_AXI),
    Step::EnableClock(SYSCLK_VOUT_TOP_AHB),
    Step::EnableClock(SYSCLK_VOUT_TOP_AXI),
    Step::EnableClock(SYSCLK_VOUT_TOP_HDMITX0_MCLK),
    Step::EnableClock(SYSCLK_I2STX0_BCLK),
    Step::DeassertReset(SYSRST_NOC_BUS_DISP_AXI),
    Step::DeassertReset(SYSRST_VOUT_TOP_SRC),
]);

/// **What the MIPI CSI-2 receiver at `0x1980_0000` needs from the ISP domain**: the clocks its
/// upstream `csi2rx` node names and their two internal parents first, then its six resets in the
/// node's order (\[linux-jh7110-dtsi\]). The pixel interfaces are gated off `mipi_rx0_pxl` and the
/// APB gate off `dom4_apb_func`, so those two dividers come first; `vin_sys` divides the SYS
/// domain's `isp_top_core`, which [`IMAGE_SIGNAL_PROCESSING_SYSTEM_BRING_UP`] enables.
///
/// A caller walks [`IMAGE_SIGNAL_PROCESSING_SYSTEM_BRING_UP`] first and turns on the PMU's
/// `JH7110_PD_ISP` domain before this plan, or the window reads nothing.
#[doc(alias = "csi2rx")]
#[doc(alias = "MIPI CSI-2")]
pub const MIPI_CSI_RECEIVER_BRING_UP: Plan<'static, ImageSignalProcessing> = Plan::new(&[
    Step::EnableClock(ISPCLK_MIPI_RECEIVE_0_PIXEL),
    Step::EnableClock(ISPCLK_VIN_PIXEL_IF0),
    Step::EnableClock(ISPCLK_VIN_PIXEL_IF1),
    Step::EnableClock(ISPCLK_VIN_PIXEL_IF2),
    Step::EnableClock(ISPCLK_VIN_PIXEL_IF3),
    Step::EnableClock(ISPCLK_DOM4_APB_FUNC),
    Step::EnableClock(ISPCLK_VIN_APB),
    Step::EnableClock(ISPCLK_VIN_SYS),
    Step::DeassertReset(ISPRST_VIN_SYS),
    Step::DeassertReset(ISPRST_VIN_APB),
    Step::DeassertReset(ISPRST_VIN_PIXEL_IF0),
    Step::DeassertReset(ISPRST_VIN_PIXEL_IF1),
    Step::DeassertReset(ISPRST_VIN_PIXEL_IF2),
    Step::DeassertReset(ISPRST_VIN_PIXEL_IF3),
]);

/// **What the DC8200 display controller at `0x2940_0000` needs from the VOUT domain**: its pixel
/// divider first, then its bus and core gates and the two pixel multiplexers, then the
/// controller's three resets (\[linux-jh7110-dtsi\], \[vendor-dts\]). The pixel multiplexers keep
/// the parent firmware left, which is the DC8200 pixel divider on a VisionFive 2.
///
/// A caller walks [`VIDEO_OUTPUT_SYSTEM_BRING_UP`] first and turns on the PMU's
/// `JH7110_PD_VOUT` domain before this plan, or the window reads nothing.
#[doc(alias = "dc8200")]
#[doc(alias = "display controller")]
pub const DISPLAY_CONTROLLER_BRING_UP: Plan<'static, VideoOutput> = Plan::new(&[
    Step::EnableClock(VOUTCLK_DC8200_PIX),
    Step::EnableClock(VOUTCLK_DC8200_AXI),
    Step::EnableClock(VOUTCLK_DC8200_CORE),
    Step::EnableClock(VOUTCLK_DC8200_AHB),
    Step::EnableClock(VOUTCLK_DC8200_PIX0),
    Step::EnableClock(VOUTCLK_DC8200_PIX1),
    Step::DeassertReset(VOUTRST_DC8200_AXI),
    Step::DeassertReset(VOUTRST_DC8200_AHB),
    Step::DeassertReset(VOUTRST_DC8200_CORE),
]);
