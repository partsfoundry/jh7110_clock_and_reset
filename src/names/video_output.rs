//! **Every clock and reset the upstream bindings name in the video output (`VOUT`) domain.**
//!
//! The `VOUT` domain numbers its clocks `JH7110_VOUTCLK_*` and its resets `JH7110_VOUTRST_*` (\[clock-ids\], \[reset-ids\]). Which clocks have no gate is Linux's `jh7110_voutclk_data` (\[linux-jh7110-vout\]).
//!
//! The crate documentation's section on the names gives the expansion of each abbreviation.

use crate::*;

// ===== VOUTCLK =====

/// **`JH7110_VOUTCLK_APB`** \[clock-ids\], **0**: the `VOUT` domain's clock 0, at byte offset `0x00`.
/// The domain's bus clock, a divider of the system domain's `vout_top_ahb` with no gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTCLK_APB")]
pub const VIDEO_OUTPUT_CLOCK_ADVANCED_PERIPHERAL_BUS: ClockId<VideoOutput> = ClockId::new(0);

/// **`JH7110_VOUTCLK_DC8200_PIX`** \[clock-ids\], **1**: the `VOUT` domain's clock 1, at byte offset `0x04`.
/// The DC8200 pixel clock, a divider with no gate; a parent of the two pixel multiplexers.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTCLK_DC8200_PIX")]
pub const VIDEO_OUTPUT_CLOCK_DC8200_PIXEL: ClockId<VideoOutput> = ClockId::new(1);

/// **`JH7110_VOUTCLK_DSI_SYS`** \[clock-ids\], **2**: the `VOUT` domain's clock 2, at byte offset `0x08`.
/// The display serial interface's system clock, a divider with no gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTCLK_DSI_SYS")]
pub const VIDEO_OUTPUT_CLOCK_DISPLAY_SERIAL_INTERFACE_SYSTEM: ClockId<VideoOutput> =
    ClockId::new(2);

/// **`JH7110_VOUTCLK_TX_ESC`** \[clock-ids\], **3**: the `VOUT` domain's clock 3, at byte offset `0x0c`.
/// The transmit escape clock, a divider with no gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTCLK_TX_ESC")]
pub const VIDEO_OUTPUT_CLOCK_TRANSMIT_ESCAPE: ClockId<VideoOutput> = ClockId::new(3);

/// **`JH7110_VOUTCLK_DC8200_AXI`** \[clock-ids\], **4**: the `VOUT` domain's clock 4, at byte offset `0x10`.
/// The DC8200's memory bus gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTCLK_DC8200_AXI")]
pub const VIDEO_OUTPUT_CLOCK_DC8200_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<VideoOutput> =
    ClockId::new(4);

/// **`JH7110_VOUTCLK_DC8200_CORE`** \[clock-ids\], **5**: the `VOUT` domain's clock 5, at byte offset `0x14`.
/// The DC8200's core gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTCLK_DC8200_CORE")]
pub const VIDEO_OUTPUT_CLOCK_DC8200_CORE: ClockId<VideoOutput> = ClockId::new(5);

/// **`JH7110_VOUTCLK_DC8200_AHB`** \[clock-ids\], **6**: the `VOUT` domain's clock 6, at byte offset `0x18`.
/// The DC8200's register bus gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTCLK_DC8200_AHB")]
pub const VIDEO_OUTPUT_CLOCK_DC8200_ADVANCED_HIGH_PERFORMANCE_BUS: ClockId<VideoOutput> =
    ClockId::new(6);

/// **`JH7110_VOUTCLK_DC8200_PIX0`** \[clock-ids\], **7**: the `VOUT` domain's clock 7, at byte offset `0x1c`.
/// The DC8200's first pixel clock, a gate and multiplexer.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTCLK_DC8200_PIX0")]
pub const VIDEO_OUTPUT_CLOCK_DC8200_PIXEL_0: ClockId<VideoOutput> = ClockId::new(7);

/// **`JH7110_VOUTCLK_DC8200_PIX1`** \[clock-ids\], **8**: the `VOUT` domain's clock 8, at byte offset `0x20`.
/// The DC8200's second pixel clock, a gate and multiplexer.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTCLK_DC8200_PIX1")]
pub const VIDEO_OUTPUT_CLOCK_DC8200_PIXEL_1: ClockId<VideoOutput> = ClockId::new(8);

/// **`JH7110_VOUTCLK_DOM_VOUT_TOP_LCD`** \[clock-ids\], **9**: the `VOUT` domain's clock 9, at byte offset `0x24`.
/// The domain's liquid crystal display clock, a gate and multiplexer.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTCLK_DOM_VOUT_TOP_LCD")]
pub const VIDEO_OUTPUT_CLOCK_DOMAIN_TOP_LIQUID_CRYSTAL_DISPLAY: ClockId<VideoOutput> =
    ClockId::new(9);

/// **`JH7110_VOUTCLK_DSITX_APB`** \[clock-ids\], **10**: the `VOUT` domain's clock 10, at byte offset `0x28`.
/// The display serial interface transmitter's bus gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTCLK_DSITX_APB")]
pub const VIDEO_OUTPUT_CLOCK_DISPLAY_SERIAL_INTERFACE_TRANSMIT_ADVANCED_PERIPHERAL_BUS: ClockId<
    VideoOutput,
> = ClockId::new(10);

/// **`JH7110_VOUTCLK_DSITX_SYS`** \[clock-ids\], **11**: the `VOUT` domain's clock 11, at byte offset `0x2c`.
/// The display serial interface transmitter's system gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTCLK_DSITX_SYS")]
pub const VIDEO_OUTPUT_CLOCK_DISPLAY_SERIAL_INTERFACE_TRANSMIT_SYSTEM: ClockId<VideoOutput> =
    ClockId::new(11);

/// **`JH7110_VOUTCLK_DSITX_DPI`** \[clock-ids\], **12**: the `VOUT` domain's clock 12, at byte offset `0x30`.
/// The display serial interface transmitter's pixel interface clock, a gate and multiplexer.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTCLK_DSITX_DPI")]
pub const VIDEO_OUTPUT_CLOCK_DISPLAY_SERIAL_INTERFACE_TRANSMIT_DISPLAY_PIXEL_INTERFACE: ClockId<
    VideoOutput,
> = ClockId::new(12);

/// **`JH7110_VOUTCLK_DSITX_TXESC`** \[clock-ids\], **13**: the `VOUT` domain's clock 13, at byte offset `0x34`.
/// The display serial interface transmitter's escape gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTCLK_DSITX_TXESC")]
pub const VIDEO_OUTPUT_CLOCK_DISPLAY_SERIAL_INTERFACE_TRANSMIT_ESCAPE: ClockId<VideoOutput> =
    ClockId::new(13);

/// **`JH7110_VOUTCLK_MIPITX_DPHY_TXESC`** \[clock-ids\], **14**: the `VOUT` domain's clock 14, at byte offset `0x38`.
/// The MIPI transmit D-PHY's escape gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTCLK_MIPITX_DPHY_TXESC")]
pub const VIDEO_OUTPUT_CLOCK_MIPI_TRANSMIT_D_PHYSICAL_LAYER_DEVICE_TRANSMIT_ESCAPE: ClockId<
    VideoOutput,
> = ClockId::new(14);

/// **`JH7110_VOUTCLK_HDMI_TX_MCLK`** \[clock-ids\], **15**: the `VOUT` domain's clock 15, at byte offset `0x3c`.
/// The HDMI transmitter's master clock gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTCLK_HDMI_TX_MCLK")]
pub const VIDEO_OUTPUT_CLOCK_HIGH_DEFINITION_MULTIMEDIA_INTERFACE_TRANSMIT_MASTER_CLOCK: ClockId<
    VideoOutput,
> = ClockId::new(15);

/// **`JH7110_VOUTCLK_HDMI_TX_BCLK`** \[clock-ids\], **16**: the `VOUT` domain's clock 16, at byte offset `0x40`.
/// The HDMI transmitter's bit clock gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTCLK_HDMI_TX_BCLK")]
pub const VIDEO_OUTPUT_CLOCK_HIGH_DEFINITION_MULTIMEDIA_INTERFACE_TRANSMIT_BIT_CLOCK: ClockId<
    VideoOutput,
> = ClockId::new(16);

/// **`JH7110_VOUTCLK_HDMI_TX_SYS`** \[clock-ids\], **17**: the `VOUT` domain's clock 17, at byte offset `0x44`.
/// The HDMI transmitter's system gate.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTCLK_HDMI_TX_SYS")]
pub const VIDEO_OUTPUT_CLOCK_HIGH_DEFINITION_MULTIMEDIA_INTERFACE_TRANSMIT_SYSTEM: ClockId<
    VideoOutput,
> = ClockId::new(17);

// ===== VOUTRST =====

/// **`JH7110_VOUTRST_DC8200_AXI`** \[reset-ids\], **0**: the `VOUT` domain's reset 0, bit 0 of the word at byte offset `0x48`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTRST_DC8200_AXI")]
pub const VIDEO_OUTPUT_RESET_DC8200_ADVANCED_EXTENSIBLE_INTERFACE: ResetId<VideoOutput> =
    ResetId::new(0);

/// **`JH7110_VOUTRST_DC8200_AHB`** \[reset-ids\], **1**: the `VOUT` domain's reset 1, bit 1 of the word at byte offset `0x48`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTRST_DC8200_AHB")]
pub const VIDEO_OUTPUT_RESET_DC8200_ADVANCED_HIGH_PERFORMANCE_BUS: ResetId<VideoOutput> =
    ResetId::new(1);

/// **`JH7110_VOUTRST_DC8200_CORE`** \[reset-ids\], **2**: the `VOUT` domain's reset 2, bit 2 of the word at byte offset `0x48`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTRST_DC8200_CORE")]
pub const VIDEO_OUTPUT_RESET_DC8200_CORE: ResetId<VideoOutput> = ResetId::new(2);

/// **`JH7110_VOUTRST_DSITX_DPI`** \[reset-ids\], **3**: the `VOUT` domain's reset 3, bit 3 of the word at byte offset `0x48`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTRST_DSITX_DPI")]
pub const VIDEO_OUTPUT_RESET_DISPLAY_SERIAL_INTERFACE_TRANSMIT_DISPLAY_PIXEL_INTERFACE: ResetId<
    VideoOutput,
> = ResetId::new(3);

/// **`JH7110_VOUTRST_DSITX_APB`** \[reset-ids\], **4**: the `VOUT` domain's reset 4, bit 4 of the word at byte offset `0x48`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTRST_DSITX_APB")]
pub const VIDEO_OUTPUT_RESET_DISPLAY_SERIAL_INTERFACE_TRANSMIT_ADVANCED_PERIPHERAL_BUS: ResetId<
    VideoOutput,
> = ResetId::new(4);

/// **`JH7110_VOUTRST_DSITX_RXESC`** \[reset-ids\], **5**: the `VOUT` domain's reset 5, bit 5 of the word at byte offset `0x48`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTRST_DSITX_RXESC")]
pub const VIDEO_OUTPUT_RESET_DISPLAY_SERIAL_INTERFACE_TRANSMIT_RECEIVE_ESCAPE: ResetId<
    VideoOutput,
> = ResetId::new(5);

/// **`JH7110_VOUTRST_DSITX_SYS`** \[reset-ids\], **6**: the `VOUT` domain's reset 6, bit 6 of the word at byte offset `0x48`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTRST_DSITX_SYS")]
pub const VIDEO_OUTPUT_RESET_DISPLAY_SERIAL_INTERFACE_TRANSMIT_SYSTEM: ResetId<VideoOutput> =
    ResetId::new(6);

/// **`JH7110_VOUTRST_DSITX_TXBYTEHS`** \[reset-ids\], **7**: the `VOUT` domain's reset 7, bit 7 of the word at byte offset `0x48`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTRST_DSITX_TXBYTEHS")]
pub const VIDEO_OUTPUT_RESET_DISPLAY_SERIAL_INTERFACE_TRANSMIT_BYTE_HIGH_SPEED: ResetId<
    VideoOutput,
> = ResetId::new(7);

/// **`JH7110_VOUTRST_DSITX_TXESC`** \[reset-ids\], **8**: the `VOUT` domain's reset 8, bit 8 of the word at byte offset `0x48`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTRST_DSITX_TXESC")]
pub const VIDEO_OUTPUT_RESET_DISPLAY_SERIAL_INTERFACE_TRANSMIT_ESCAPE: ResetId<VideoOutput> =
    ResetId::new(8);

/// **`JH7110_VOUTRST_HDMI_TX_HDMI`** \[reset-ids\], **9**: the `VOUT` domain's reset 9, bit 9 of the word at byte offset `0x48`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTRST_HDMI_TX_HDMI")]
pub const VIDEO_OUTPUT_RESET_HIGH_DEFINITION_MULTIMEDIA_INTERFACE_TRANSMIT: ResetId<VideoOutput> =
    ResetId::new(9);

/// **`JH7110_VOUTRST_MIPITX_DPHY_SYS`** \[reset-ids\], **10**: the `VOUT` domain's reset 10, bit 10 of the word at byte offset `0x48`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTRST_MIPITX_DPHY_SYS")]
pub const VIDEO_OUTPUT_RESET_MIPI_TRANSMIT_D_PHYSICAL_LAYER_DEVICE_SYSTEM: ResetId<VideoOutput> =
    ResetId::new(10);

/// **`JH7110_VOUTRST_MIPITX_DPHY_TXBYTEHS`** \[reset-ids\], **11**: the `VOUT` domain's reset 11, bit 11 of the word at byte offset `0x48`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "JH7110_VOUTRST_MIPITX_DPHY_TXBYTEHS")]
pub const VIDEO_OUTPUT_RESET_MIPI_TRANSMIT_D_PHYSICAL_LAYER_DEVICE_TRANSMIT_BYTE_HIGH_SPEED:
    ResetId<VideoOutput> = ResetId::new(11);

/// Every clock the `VOUTCLK` binding names, in binding order, for the test that reads the header.
#[cfg(test)]
pub(crate) const VIDEO_OUTPUT_CLOCKS: &[(&str, ClockId<VideoOutput>)] = &[
    (
        "JH7110_VOUTCLK_APB",
        VIDEO_OUTPUT_CLOCK_ADVANCED_PERIPHERAL_BUS,
    ),
    ("JH7110_VOUTCLK_DC8200_PIX", VIDEO_OUTPUT_CLOCK_DC8200_PIXEL),
    (
        "JH7110_VOUTCLK_DSI_SYS",
        VIDEO_OUTPUT_CLOCK_DISPLAY_SERIAL_INTERFACE_SYSTEM,
    ),
    ("JH7110_VOUTCLK_TX_ESC", VIDEO_OUTPUT_CLOCK_TRANSMIT_ESCAPE),
    (
        "JH7110_VOUTCLK_DC8200_AXI",
        VIDEO_OUTPUT_CLOCK_DC8200_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
    ("JH7110_VOUTCLK_DC8200_CORE", VIDEO_OUTPUT_CLOCK_DC8200_CORE),
    (
        "JH7110_VOUTCLK_DC8200_AHB",
        VIDEO_OUTPUT_CLOCK_DC8200_ADVANCED_HIGH_PERFORMANCE_BUS,
    ),
    (
        "JH7110_VOUTCLK_DC8200_PIX0",
        VIDEO_OUTPUT_CLOCK_DC8200_PIXEL_0,
    ),
    (
        "JH7110_VOUTCLK_DC8200_PIX1",
        VIDEO_OUTPUT_CLOCK_DC8200_PIXEL_1,
    ),
    (
        "JH7110_VOUTCLK_DOM_VOUT_TOP_LCD",
        VIDEO_OUTPUT_CLOCK_DOMAIN_TOP_LIQUID_CRYSTAL_DISPLAY,
    ),
    (
        "JH7110_VOUTCLK_DSITX_APB",
        VIDEO_OUTPUT_CLOCK_DISPLAY_SERIAL_INTERFACE_TRANSMIT_ADVANCED_PERIPHERAL_BUS,
    ),
    (
        "JH7110_VOUTCLK_DSITX_SYS",
        VIDEO_OUTPUT_CLOCK_DISPLAY_SERIAL_INTERFACE_TRANSMIT_SYSTEM,
    ),
    (
        "JH7110_VOUTCLK_DSITX_DPI",
        VIDEO_OUTPUT_CLOCK_DISPLAY_SERIAL_INTERFACE_TRANSMIT_DISPLAY_PIXEL_INTERFACE,
    ),
    (
        "JH7110_VOUTCLK_DSITX_TXESC",
        VIDEO_OUTPUT_CLOCK_DISPLAY_SERIAL_INTERFACE_TRANSMIT_ESCAPE,
    ),
    (
        "JH7110_VOUTCLK_MIPITX_DPHY_TXESC",
        VIDEO_OUTPUT_CLOCK_MIPI_TRANSMIT_D_PHYSICAL_LAYER_DEVICE_TRANSMIT_ESCAPE,
    ),
    (
        "JH7110_VOUTCLK_HDMI_TX_MCLK",
        VIDEO_OUTPUT_CLOCK_HIGH_DEFINITION_MULTIMEDIA_INTERFACE_TRANSMIT_MASTER_CLOCK,
    ),
    (
        "JH7110_VOUTCLK_HDMI_TX_BCLK",
        VIDEO_OUTPUT_CLOCK_HIGH_DEFINITION_MULTIMEDIA_INTERFACE_TRANSMIT_BIT_CLOCK,
    ),
    (
        "JH7110_VOUTCLK_HDMI_TX_SYS",
        VIDEO_OUTPUT_CLOCK_HIGH_DEFINITION_MULTIMEDIA_INTERFACE_TRANSMIT_SYSTEM,
    ),
];

/// Every reset the `VOUTRST` binding names, in binding order, for the test that reads the header.
#[cfg(test)]
pub(crate) const VIDEO_OUTPUT_RESETS: &[(&str, ResetId<VideoOutput>)] = &[
    (
        "JH7110_VOUTRST_DC8200_AXI",
        VIDEO_OUTPUT_RESET_DC8200_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
    (
        "JH7110_VOUTRST_DC8200_AHB",
        VIDEO_OUTPUT_RESET_DC8200_ADVANCED_HIGH_PERFORMANCE_BUS,
    ),
    ("JH7110_VOUTRST_DC8200_CORE", VIDEO_OUTPUT_RESET_DC8200_CORE),
    (
        "JH7110_VOUTRST_DSITX_DPI",
        VIDEO_OUTPUT_RESET_DISPLAY_SERIAL_INTERFACE_TRANSMIT_DISPLAY_PIXEL_INTERFACE,
    ),
    (
        "JH7110_VOUTRST_DSITX_APB",
        VIDEO_OUTPUT_RESET_DISPLAY_SERIAL_INTERFACE_TRANSMIT_ADVANCED_PERIPHERAL_BUS,
    ),
    (
        "JH7110_VOUTRST_DSITX_RXESC",
        VIDEO_OUTPUT_RESET_DISPLAY_SERIAL_INTERFACE_TRANSMIT_RECEIVE_ESCAPE,
    ),
    (
        "JH7110_VOUTRST_DSITX_SYS",
        VIDEO_OUTPUT_RESET_DISPLAY_SERIAL_INTERFACE_TRANSMIT_SYSTEM,
    ),
    (
        "JH7110_VOUTRST_DSITX_TXBYTEHS",
        VIDEO_OUTPUT_RESET_DISPLAY_SERIAL_INTERFACE_TRANSMIT_BYTE_HIGH_SPEED,
    ),
    (
        "JH7110_VOUTRST_DSITX_TXESC",
        VIDEO_OUTPUT_RESET_DISPLAY_SERIAL_INTERFACE_TRANSMIT_ESCAPE,
    ),
    (
        "JH7110_VOUTRST_HDMI_TX_HDMI",
        VIDEO_OUTPUT_RESET_HIGH_DEFINITION_MULTIMEDIA_INTERFACE_TRANSMIT,
    ),
    (
        "JH7110_VOUTRST_MIPITX_DPHY_SYS",
        VIDEO_OUTPUT_RESET_MIPI_TRANSMIT_D_PHYSICAL_LAYER_DEVICE_SYSTEM,
    ),
    (
        "JH7110_VOUTRST_MIPITX_DPHY_TXBYTEHS",
        VIDEO_OUTPUT_RESET_MIPI_TRANSMIT_D_PHYSICAL_LAYER_DEVICE_TRANSMIT_BYTE_HIGH_SPEED,
    ),
];
