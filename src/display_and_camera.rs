//! **The image signal processor (ISP) and video output (VOUT) domains**: their marker types,
//! register counts and windows, and a bring-up plan for one block in each. Their clocks and resets
//! are named with the other domains' (the crate documentation's section on the names).
//!
//! These are the two domains a camera pipeline and a display need, and neither answers a register
//! until its power domain and its parent clocks in [`SYSTEM`] are on. Each domain's own constant
//! documents both, and the two system plans named here take the parent steps.

use crate::*;

/// **The image signal processor (ISP) domain, as a type.** It marks a
/// [`ClockId`], [`ResetId`], [`Step`], [`Plan`], [`Domain`], [`RegisterWindow`] or
/// [`WindowLocation`] as belonging to [`IMAGE_SIGNAL_PROCESSOR`].
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "isp")]
#[doc(alias = "ISP")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ImageSignalProcessor {}

/// **The video output (VOUT) domain, as a type.** It marks what belongs to [`VIDEO_OUTPUT`].
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "vout")]
#[doc(alias = "VOUT")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum VideoOutput {}

/// **The ISP domain**, the `ispcrg` controller of the camera pipeline.
///
/// Offsets from Linux's `jh7110_isp_info` (\[linux-jh7110-reset\]: the assert selector at `0x38`,
/// the status at `0x3c`); the counts from the bindings' `JH7110_ISPRST_END` (12, \[reset-ids\])
/// and `JH7110_ISPCLK_END` (14, \[clock-ids\]).
///
/// **The domain is unreachable until two things outside it are on.** The power controller
/// (`starfive,jh7110-pmu` at `0x1703_0000`) must have turned on the `JH7110_PD_ISP` power domain
/// (5, \[pmu-ids\]). This crate makes no step of the power controller (\[dts\]), since it is
/// neither a clock nor a reset. Linux's `jh7110_pmu_set_state` turns a domain on in five accesses
/// to that window (\[linux-jh7110-pmu\]), with `mask` the domain's bit, here `1 << 5`:
///
/// 1. write `mask` to `SW_TURN_ON_POWER`, offset `0x0c`;
/// 2. write `0xff` to `SW_ENCOURAGE`, offset `0x44`, which resets the controller's command parser;
/// 3. write `0x05` to `SW_ENCOURAGE`;
/// 4. write `0x50` to `SW_ENCOURAGE`;
/// 5. read `CURR_POWER_MODE`, offset `0x80`, until `mask` reads set. Linux reads every
///    microsecond and gives up after 100 microseconds.
///
/// Linux makes none of the five when `mask` already reads set in `CURR_POWER_MODE`.
///
/// Its parent clocks and resets are in [`SYSTEM`]: the three clocks and three resets the `ispcrg`
/// node names (\[dts\]). Walk [`IMAGE_SIGNAL_PROCESSOR_SYSTEM_BRING_UP`] before any step of this
/// domain.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "isp")]
pub const IMAGE_SIGNAL_PROCESSOR: Domain<ImageSignalProcessor> = Domain::new(0x38, 0x3c, 12, 14);

/// The ISP domain's window, `0x1981_0000`, size `0x1_0000`: the upstream tree's `ispcrg` node and
/// the vendor `clkisp` and `rstgen` windows (\[dts\], \[vendor-dts\]).
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
pub const IMAGE_SIGNAL_PROCESSOR_BASE_PHYSICAL_ADDRESS: u64 = 0x1981_0000;

/// The ISP window's size, `0x10000` in every tree that names it.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
pub const IMAGE_SIGNAL_PROCESSOR_SIZE_BYTES: u64 = 0x1_0000;

/// **The VOUT domain**, the `voutcrg` controller of the display, High-Definition Multimedia Interface (HDMI) and
/// MIPI (mobile industry processor interface) Display Serial Interface (DSI) outputs.
///
/// Offsets from Linux's `jh7110_vout_info` (\[linux-jh7110-reset\]: the assert selector at `0x48`,
/// the status at `0x4c`); the counts from the bindings' `JH7110_VOUTRST_END` (12, \[reset-ids\])
/// and `JH7110_VOUTCLK_END` (18, \[clock-ids\]).
///
/// **The domain is unreachable until two things outside it are on.** The power controller must
/// have turned on the `JH7110_PD_VOUT` power domain (4, \[pmu-ids\]), with the five accesses
/// [`IMAGE_SIGNAL_PROCESSOR`] lists and `mask` `1 << 4`. Its parent clocks and resets are in [`SYSTEM`]: those the
/// `voutcrg` node names (\[dts\]). Walk [`VIDEO_OUTPUT_SYSTEM_BRING_UP`] before any step of this
/// domain.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "vout")]
pub const VIDEO_OUTPUT: Domain<VideoOutput> = Domain::new(0x48, 0x4c, 12, 18);

/// The VOUT domain's window, `0x295c_0000`, size `0x1_0000`: the upstream tree's `voutcrg` node
/// and the vendor `clkvout` and `rstgen` windows (\[dts\], \[vendor-dts\]).
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
pub const VIDEO_OUTPUT_BASE_PHYSICAL_ADDRESS: u64 = 0x295c_0000;

/// The VOUT window's size, `0x10000` in every tree that names it.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
pub const VIDEO_OUTPUT_SIZE_BYTES: u64 = 0x1_0000;

/// **What the ISP controller needs from the SYS domain before its window answers**: the three
/// clocks and three resets the upstream `ispcrg` node names (\[dts\]), clocks first. Linux's ISP
/// clock driver enables its two top clocks and deasserts all three resets before it registers a
/// clock (\[linux-jh7110-isp\]). Each of the three clocks has a gate. This plan is the parent half;
/// walk [`MIPI_CAMERA_SERIAL_INTERFACE_2_RECEIVER_BRING_UP`] after it, once the power controller has
/// turned on `JH7110_PD_ISP`.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "ispcrg")]
pub const IMAGE_SIGNAL_PROCESSOR_SYSTEM_BRING_UP: Plan<'static, System> = Plan::new(&[
    Step::EnableClock(SYSTEM_CLOCK_IMAGE_SIGNAL_PROCESSOR_TOP_CORE),
    Step::EnableClock(SYSTEM_CLOCK_IMAGE_SIGNAL_PROCESSOR_TOP_ADVANCED_EXTENSIBLE_INTERFACE),
    Step::EnableClock(
        SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_IMAGE_SIGNAL_PROCESSOR_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
    Step::DeassertReset(SYSTEM_RESET_IMAGE_SIGNAL_PROCESSOR_TOP),
    Step::DeassertReset(SYSTEM_RESET_IMAGE_SIGNAL_PROCESSOR_TOP_ADVANCED_EXTENSIBLE_INTERFACE),
    Step::DeassertReset(
        SYSTEM_RESET_NETWORK_ON_CHIP_BUS_IMAGE_SIGNAL_PROCESSOR_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
]);

/// **What the VOUT controller needs from the SYS domain before its window answers**: the gated
/// clocks and the reset the upstream `voutcrg` node names (\[dts\]), and the display controller's
/// network-on-chip port, which only the vendor `dc8200` node names (\[vendor-dts\]), clocks first.
///
/// The `voutcrg` node also names `JH7110_SYSCLK_I2STX0_BCLK` (165), the parent of the
/// transmitter's bit clock. It is a multiplexer with no gate, so its word reads back with bit 31
/// clear and a walk that enabled it would stop there; it is left out, and it passes its parent's
/// clock as it is.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "voutcrg")]
pub const VIDEO_OUTPUT_SYSTEM_BRING_UP: Plan<'static, System> = Plan::new(&[
    Step::EnableClock(SYSTEM_CLOCK_VIDEO_OUTPUT_SOURCE),
    Step::EnableClock(SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_DISPLAY_ADVANCED_EXTENSIBLE_INTERFACE),
    Step::EnableClock(SYSTEM_CLOCK_VIDEO_OUTPUT_TOP_ADVANCED_HIGH_PERFORMANCE_BUS),
    Step::EnableClock(SYSTEM_CLOCK_VIDEO_OUTPUT_TOP_ADVANCED_EXTENSIBLE_INTERFACE),
    Step::EnableClock(
        SYSTEM_CLOCK_VIDEO_OUTPUT_TOP_HIGH_DEFINITION_MULTIMEDIA_INTERFACE_TRANSMIT_0_MASTER_CLOCK,
    ),
    Step::DeassertReset(SYSTEM_RESET_NETWORK_ON_CHIP_BUS_DISPLAY_ADVANCED_EXTENSIBLE_INTERFACE),
    Step::DeassertReset(SYSTEM_RESET_VIDEO_OUTPUT_TOP_SOURCE),
]);

/// **What the MIPI camera serial interface 2 receiver at `0x1980_0000` needs from the ISP
/// domain**: the gated clocks its upstream `csi2rx` node names, then its six resets in the node's
/// order (\[dts\]).
///
/// The node also names `JH7110_ISPCLK_VIN_SYS`, and the gates' parents are
/// `JH7110_ISPCLK_MIPI_RX0_PXL` (the pixel interfaces') and `JH7110_ISPCLK_DOM4_APB_FUNC` (the bus
/// gate's). All three are dividers with no gate (\[linux-jh7110-isp\]): each passes its parent's
/// clock once the [`IMAGE_SIGNAL_PROCESSOR_SYSTEM_BRING_UP`] clocks run, and each word reads back
/// with bit 31 clear, so a walk that enabled one would stop there. None is a step.
///
/// A caller walks [`IMAGE_SIGNAL_PROCESSOR_SYSTEM_BRING_UP`] first and turns on
/// `JH7110_PD_ISP` before this plan, or the window reads nothing.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "csi2rx")]
#[doc(alias = "MIPI CSI-2")]
pub const MIPI_CAMERA_SERIAL_INTERFACE_2_RECEIVER_BRING_UP: Plan<'static, ImageSignalProcessor> =
    Plan::new(&[
        Step::EnableClock(IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_PIXEL_INTERFACE_0),
        Step::EnableClock(IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_PIXEL_INTERFACE_1),
        Step::EnableClock(IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_PIXEL_INTERFACE_2),
        Step::EnableClock(IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_PIXEL_INTERFACE_3),
        Step::EnableClock(IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_ADVANCED_PERIPHERAL_BUS),
        Step::DeassertReset(IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_SYSTEM),
        Step::DeassertReset(IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_ADVANCED_PERIPHERAL_BUS),
        Step::DeassertReset(IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_PIXEL_INTERFACE_0),
        Step::DeassertReset(IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_PIXEL_INTERFACE_1),
        Step::DeassertReset(IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_PIXEL_INTERFACE_2),
        Step::DeassertReset(IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_PIXEL_INTERFACE_3),
    ]);

/// **What the DC8200 display controller at `0x2940_0000` needs from the VOUT domain**: its bus
/// and core gates and its two pixel clocks, then its three resets. The upstream tree has no node
/// for the controller; the vendor `dc8200` node names these (\[vendor-dts\]).
///
/// The pixel clocks' parent `JH7110_VOUTCLK_DC8200_PIX` is a divider with no gate
/// (\[linux-jh7110-vout\]): it passes the `vout_src` clock once [`VIDEO_OUTPUT_SYSTEM_BRING_UP`]
/// runs, and its word reads back with bit 31 clear, so it is not a step. The pixel clocks keep the
/// parent firmware left.
///
/// A caller walks [`VIDEO_OUTPUT_SYSTEM_BRING_UP`] first and turns on
/// `JH7110_PD_VOUT` before this plan, or the window reads nothing.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "dc8200")]
#[doc(alias = "display controller")]
pub const DISPLAY_CONTROLLER_BRING_UP: Plan<'static, VideoOutput> = Plan::new(&[
    Step::EnableClock(VIDEO_OUTPUT_CLOCK_DC8200_ADVANCED_EXTENSIBLE_INTERFACE),
    Step::EnableClock(VIDEO_OUTPUT_CLOCK_DC8200_CORE),
    Step::EnableClock(VIDEO_OUTPUT_CLOCK_DC8200_ADVANCED_HIGH_PERFORMANCE_BUS),
    Step::EnableClock(VIDEO_OUTPUT_CLOCK_DC8200_PIXEL_0),
    Step::EnableClock(VIDEO_OUTPUT_CLOCK_DC8200_PIXEL_1),
    Step::DeassertReset(VIDEO_OUTPUT_RESET_DC8200_ADVANCED_EXTENSIBLE_INTERFACE),
    Step::DeassertReset(VIDEO_OUTPUT_RESET_DC8200_ADVANCED_HIGH_PERFORMANCE_BUS),
    Step::DeassertReset(VIDEO_OUTPUT_RESET_DC8200_CORE),
]);
