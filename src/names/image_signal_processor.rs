//! **Every clock and reset the upstream bindings name in the image signal processor (`ISP`) domain.**
//!
//! The `ISP` domain numbers its clocks `JH7110_ISPCLK_*` and its resets `JH7110_ISPRST_*` (\[clock-ids\], \[reset-ids\]). Which clocks have no gate is Linux's `jh7110_ispclk_data` (\[linux-jh7110-isp\]).
//!
//! The crate documentation's section on the names gives the expansion of each abbreviation.

use crate::*;

// ===== ISPCLK =====

/// **`JH7110_ISPCLK_DOM4_APB_FUNC`** \[clock-ids\], **0**: the `ISP` domain's clock 0, at byte offset `0x00`.
/// Domain 4's advanced peripheral bus function clock, a divider with no gate; the parent of the video input's bus gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPCLK_DOM4_APB_FUNC")]
pub const IMAGE_SIGNAL_PROCESSOR_CLOCK_DOMAIN_4_ADVANCED_PERIPHERAL_BUS_FUNCTION: ClockId<
    ImageSignalProcessor,
> = ClockId::new(0);

/// **`JH7110_ISPCLK_MIPI_RX0_PXL`** \[clock-ids\], **1**: the `ISP` domain's clock 1, at byte offset `0x04`.
/// The MIPI receiver's pixel clock, a divider with no gate; the parent of the four pixel interfaces.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPCLK_MIPI_RX0_PXL")]
pub const IMAGE_SIGNAL_PROCESSOR_CLOCK_MIPI_RECEIVE_0_PIXEL: ClockId<ImageSignalProcessor> =
    ClockId::new(1);

/// **`JH7110_ISPCLK_DVP_INV`** \[clock-ids\], **2**: the `ISP` domain's clock 2, at byte offset `0x08`.
/// The digital video port clock, inverted; an inverter with no gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPCLK_DVP_INV")]
pub const IMAGE_SIGNAL_PROCESSOR_CLOCK_DIGITAL_VIDEO_PORT_INVERTED: ClockId<ImageSignalProcessor> =
    ClockId::new(2);

/// **`JH7110_ISPCLK_M31DPHY_CFG_IN`** \[clock-ids\], **3**: the `ISP` domain's clock 3, at byte offset `0x0c`.
/// The M31 D-PHY's configuration input, a divider with no gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPCLK_M31DPHY_CFG_IN")]
pub const IMAGE_SIGNAL_PROCESSOR_CLOCK_M31_D_PHYSICAL_LAYER_DEVICE_CONFIGURATION_INPUT: ClockId<
    ImageSignalProcessor,
> = ClockId::new(3);

/// **`JH7110_ISPCLK_M31DPHY_REF_IN`** \[clock-ids\], **4**: the `ISP` domain's clock 4, at byte offset `0x10`.
/// The M31 D-PHY's reference input, a divider with no gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPCLK_M31DPHY_REF_IN")]
pub const IMAGE_SIGNAL_PROCESSOR_CLOCK_M31_D_PHYSICAL_LAYER_DEVICE_REFERENCE_INPUT: ClockId<
    ImageSignalProcessor,
> = ClockId::new(4);

/// **`JH7110_ISPCLK_M31DPHY_TX_ESC_LAN0`** \[clock-ids\], **5**: the `ISP` domain's clock 5, at byte offset `0x14`.
/// The M31 D-PHY's transmit escape clock for lane 0, a divider with no gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPCLK_M31DPHY_TX_ESC_LAN0")]
pub const IMAGE_SIGNAL_PROCESSOR_CLOCK_M31_D_PHYSICAL_LAYER_DEVICE_TRANSMIT_ESCAPE_LANE_0: ClockId<
    ImageSignalProcessor,
> = ClockId::new(5);

/// **`JH7110_ISPCLK_VIN_APB`** \[clock-ids\], **6**: the `ISP` domain's clock 6, at byte offset `0x18`.
/// The video input's bus gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPCLK_VIN_APB")]
pub const IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_ADVANCED_PERIPHERAL_BUS: ClockId<
    ImageSignalProcessor,
> = ClockId::new(6);

/// **`JH7110_ISPCLK_VIN_SYS`** \[clock-ids\], **7**: the `ISP` domain's clock 7, at byte offset `0x1c`.
/// The video input's system clock, the camera serial interface receiver's `sys_clk`; a divider with no gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPCLK_VIN_SYS")]
pub const IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_SYSTEM: ClockId<ImageSignalProcessor> =
    ClockId::new(7);

/// **`JH7110_ISPCLK_VIN_PIXEL_IF0`** \[clock-ids\], **8**: the `ISP` domain's clock 8, at byte offset `0x20`.
/// Pixel interface 0's gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPCLK_VIN_PIXEL_IF0")]
pub const IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_PIXEL_INTERFACE_0: ClockId<
    ImageSignalProcessor,
> = ClockId::new(8);

/// **`JH7110_ISPCLK_VIN_PIXEL_IF1`** \[clock-ids\], **9**: the `ISP` domain's clock 9, at byte offset `0x24`.
/// Pixel interface 1's gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPCLK_VIN_PIXEL_IF1")]
pub const IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_PIXEL_INTERFACE_1: ClockId<
    ImageSignalProcessor,
> = ClockId::new(9);

/// **`JH7110_ISPCLK_VIN_PIXEL_IF2`** \[clock-ids\], **10**: the `ISP` domain's clock 10, at byte offset `0x28`.
/// Pixel interface 2's gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPCLK_VIN_PIXEL_IF2")]
pub const IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_PIXEL_INTERFACE_2: ClockId<
    ImageSignalProcessor,
> = ClockId::new(10);

/// **`JH7110_ISPCLK_VIN_PIXEL_IF3`** \[clock-ids\], **11**: the `ISP` domain's clock 11, at byte offset `0x2c`.
/// Pixel interface 3's gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPCLK_VIN_PIXEL_IF3")]
pub const IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_PIXEL_INTERFACE_3: ClockId<
    ImageSignalProcessor,
> = ClockId::new(11);

/// **`JH7110_ISPCLK_VIN_P_AXI_WR`** \[clock-ids\], **12**: the `ISP` domain's clock 12, at byte offset `0x30`.
/// The video input's write port clock, a multiplexer with no gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPCLK_VIN_P_AXI_WR")]
pub const IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_P_ADVANCED_EXTENSIBLE_INTERFACE_WRITE: ClockId<
    ImageSignalProcessor,
> = ClockId::new(12);

/// **`JH7110_ISPCLK_ISPV2_TOP_WRAPPER_C`** \[clock-ids\], **13**: the `ISP` domain's clock 13, at byte offset `0x34`.
/// The ISP version 2 top wrapper's clock, a gate and multiplexer.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPCLK_ISPV2_TOP_WRAPPER_C")]
pub const IMAGE_SIGNAL_PROCESSOR_CLOCK_VERSION_2_TOP_WRAPPER_C: ClockId<ImageSignalProcessor> =
    ClockId::new(13);

// ===== ISPRST =====

/// **`JH7110_ISPRST_ISPV2_TOP_WRAPPER_P`** \[reset-ids\], **0**: the `ISP` domain's reset 0, bit 0 of the word at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPRST_ISPV2_TOP_WRAPPER_P")]
pub const IMAGE_SIGNAL_PROCESSOR_RESET_VERSION_2_TOP_WRAPPER_P: ResetId<ImageSignalProcessor> =
    ResetId::new(0);

/// **`JH7110_ISPRST_ISPV2_TOP_WRAPPER_C`** \[reset-ids\], **1**: the `ISP` domain's reset 1, bit 1 of the word at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPRST_ISPV2_TOP_WRAPPER_C")]
pub const IMAGE_SIGNAL_PROCESSOR_RESET_VERSION_2_TOP_WRAPPER_C: ResetId<ImageSignalProcessor> =
    ResetId::new(1);

/// **`JH7110_ISPRST_M31DPHY_HW`** \[reset-ids\], **2**: the `ISP` domain's reset 2, bit 2 of the word at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPRST_M31DPHY_HW")]
pub const IMAGE_SIGNAL_PROCESSOR_RESET_M31_D_PHYSICAL_LAYER_DEVICE_HARDWARE: ResetId<
    ImageSignalProcessor,
> = ResetId::new(2);

/// **`JH7110_ISPRST_M31DPHY_B09_AON`** \[reset-ids\], **3**: the `ISP` domain's reset 3, bit 3 of the word at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPRST_M31DPHY_B09_AON")]
pub const IMAGE_SIGNAL_PROCESSOR_RESET_M31_D_PHYSICAL_LAYER_DEVICE_B09_ALWAYS_ON: ResetId<
    ImageSignalProcessor,
> = ResetId::new(3);

/// **`JH7110_ISPRST_VIN_APB`** \[reset-ids\], **4**: the `ISP` domain's reset 4, bit 4 of the word at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPRST_VIN_APB")]
pub const IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_ADVANCED_PERIPHERAL_BUS: ResetId<
    ImageSignalProcessor,
> = ResetId::new(4);

/// **`JH7110_ISPRST_VIN_PIXEL_IF0`** \[reset-ids\], **5**: the `ISP` domain's reset 5, bit 5 of the word at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPRST_VIN_PIXEL_IF0")]
pub const IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_PIXEL_INTERFACE_0: ResetId<
    ImageSignalProcessor,
> = ResetId::new(5);

/// **`JH7110_ISPRST_VIN_PIXEL_IF1`** \[reset-ids\], **6**: the `ISP` domain's reset 6, bit 6 of the word at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPRST_VIN_PIXEL_IF1")]
pub const IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_PIXEL_INTERFACE_1: ResetId<
    ImageSignalProcessor,
> = ResetId::new(6);

/// **`JH7110_ISPRST_VIN_PIXEL_IF2`** \[reset-ids\], **7**: the `ISP` domain's reset 7, bit 7 of the word at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPRST_VIN_PIXEL_IF2")]
pub const IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_PIXEL_INTERFACE_2: ResetId<
    ImageSignalProcessor,
> = ResetId::new(7);

/// **`JH7110_ISPRST_VIN_PIXEL_IF3`** \[reset-ids\], **8**: the `ISP` domain's reset 8, bit 8 of the word at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPRST_VIN_PIXEL_IF3")]
pub const IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_PIXEL_INTERFACE_3: ResetId<
    ImageSignalProcessor,
> = ResetId::new(8);

/// **`JH7110_ISPRST_VIN_SYS`** \[reset-ids\], **9**: the `ISP` domain's reset 9, bit 9 of the word at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPRST_VIN_SYS")]
pub const IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_SYSTEM: ResetId<ImageSignalProcessor> =
    ResetId::new(9);

/// **`JH7110_ISPRST_VIN_P_AXI_RD`** \[reset-ids\], **10**: the `ISP` domain's reset 10, bit 10 of the word at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPRST_VIN_P_AXI_RD")]
pub const IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_P_ADVANCED_EXTENSIBLE_INTERFACE_READ: ResetId<
    ImageSignalProcessor,
> = ResetId::new(10);

/// **`JH7110_ISPRST_VIN_P_AXI_WR`** \[reset-ids\], **11**: the `ISP` domain's reset 11, bit 11 of the word at byte offset `0x38`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_ISPRST_VIN_P_AXI_WR")]
pub const IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_P_ADVANCED_EXTENSIBLE_INTERFACE_WRITE: ResetId<
    ImageSignalProcessor,
> = ResetId::new(11);

/// Every clock the `ISPCLK` binding names, in binding order, for the test that reads the header.
#[cfg(test)]
pub(crate) const IMAGE_SIGNAL_PROCESSOR_CLOCKS: &[(&str, ClockId<ImageSignalProcessor>)] = &[
    (
        "JH7110_ISPCLK_DOM4_APB_FUNC",
        IMAGE_SIGNAL_PROCESSOR_CLOCK_DOMAIN_4_ADVANCED_PERIPHERAL_BUS_FUNCTION,
    ),
    (
        "JH7110_ISPCLK_MIPI_RX0_PXL",
        IMAGE_SIGNAL_PROCESSOR_CLOCK_MIPI_RECEIVE_0_PIXEL,
    ),
    (
        "JH7110_ISPCLK_DVP_INV",
        IMAGE_SIGNAL_PROCESSOR_CLOCK_DIGITAL_VIDEO_PORT_INVERTED,
    ),
    (
        "JH7110_ISPCLK_M31DPHY_CFG_IN",
        IMAGE_SIGNAL_PROCESSOR_CLOCK_M31_D_PHYSICAL_LAYER_DEVICE_CONFIGURATION_INPUT,
    ),
    (
        "JH7110_ISPCLK_M31DPHY_REF_IN",
        IMAGE_SIGNAL_PROCESSOR_CLOCK_M31_D_PHYSICAL_LAYER_DEVICE_REFERENCE_INPUT,
    ),
    (
        "JH7110_ISPCLK_M31DPHY_TX_ESC_LAN0",
        IMAGE_SIGNAL_PROCESSOR_CLOCK_M31_D_PHYSICAL_LAYER_DEVICE_TRANSMIT_ESCAPE_LANE_0,
    ),
    (
        "JH7110_ISPCLK_VIN_APB",
        IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_ADVANCED_PERIPHERAL_BUS,
    ),
    (
        "JH7110_ISPCLK_VIN_SYS",
        IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_SYSTEM,
    ),
    (
        "JH7110_ISPCLK_VIN_PIXEL_IF0",
        IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_PIXEL_INTERFACE_0,
    ),
    (
        "JH7110_ISPCLK_VIN_PIXEL_IF1",
        IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_PIXEL_INTERFACE_1,
    ),
    (
        "JH7110_ISPCLK_VIN_PIXEL_IF2",
        IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_PIXEL_INTERFACE_2,
    ),
    (
        "JH7110_ISPCLK_VIN_PIXEL_IF3",
        IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_PIXEL_INTERFACE_3,
    ),
    (
        "JH7110_ISPCLK_VIN_P_AXI_WR",
        IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_P_ADVANCED_EXTENSIBLE_INTERFACE_WRITE,
    ),
    (
        "JH7110_ISPCLK_ISPV2_TOP_WRAPPER_C",
        IMAGE_SIGNAL_PROCESSOR_CLOCK_VERSION_2_TOP_WRAPPER_C,
    ),
];

/// Every reset the `ISPRST` binding names, in binding order, for the test that reads the header.
#[cfg(test)]
pub(crate) const IMAGE_SIGNAL_PROCESSOR_RESETS: &[(&str, ResetId<ImageSignalProcessor>)] = &[
    (
        "JH7110_ISPRST_ISPV2_TOP_WRAPPER_P",
        IMAGE_SIGNAL_PROCESSOR_RESET_VERSION_2_TOP_WRAPPER_P,
    ),
    (
        "JH7110_ISPRST_ISPV2_TOP_WRAPPER_C",
        IMAGE_SIGNAL_PROCESSOR_RESET_VERSION_2_TOP_WRAPPER_C,
    ),
    (
        "JH7110_ISPRST_M31DPHY_HW",
        IMAGE_SIGNAL_PROCESSOR_RESET_M31_D_PHYSICAL_LAYER_DEVICE_HARDWARE,
    ),
    (
        "JH7110_ISPRST_M31DPHY_B09_AON",
        IMAGE_SIGNAL_PROCESSOR_RESET_M31_D_PHYSICAL_LAYER_DEVICE_B09_ALWAYS_ON,
    ),
    (
        "JH7110_ISPRST_VIN_APB",
        IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_ADVANCED_PERIPHERAL_BUS,
    ),
    (
        "JH7110_ISPRST_VIN_PIXEL_IF0",
        IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_PIXEL_INTERFACE_0,
    ),
    (
        "JH7110_ISPRST_VIN_PIXEL_IF1",
        IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_PIXEL_INTERFACE_1,
    ),
    (
        "JH7110_ISPRST_VIN_PIXEL_IF2",
        IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_PIXEL_INTERFACE_2,
    ),
    (
        "JH7110_ISPRST_VIN_PIXEL_IF3",
        IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_PIXEL_INTERFACE_3,
    ),
    (
        "JH7110_ISPRST_VIN_SYS",
        IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_SYSTEM,
    ),
    (
        "JH7110_ISPRST_VIN_P_AXI_RD",
        IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_P_ADVANCED_EXTENSIBLE_INTERFACE_READ,
    ),
    (
        "JH7110_ISPRST_VIN_P_AXI_WR",
        IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_P_ADVANCED_EXTENSIBLE_INTERFACE_WRITE,
    ),
];
