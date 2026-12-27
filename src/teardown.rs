//! **The teardown direction**: the steps that take a device down, the plan that holds them, and
//! one teardown plan for each fixed bring-up plan but the STG bus's, in the reverse order, so that a
//! teardown asserts every reset before it gates a clock.
//!
//! A teardown step is a [`TearDownStep`] and its plan a [`TearDownPlan`], types of their own
//! beside [`Step`] and [`Plan`], so a plan carries its direction: [`tear_down`](crate::tear_down)
//! takes only a teardown plan and [`bring_up`](crate::bring_up) only a bring-up plan. The
//! Ethernet controller's teardown spans two domains, so it is a [`Gmac0TearDown`] of two plans, one
//! per domain.

use crate::*;

/// **A single step of a device's teardown in the domain `D`**, in the order it must be taken: the
/// reverse direction of a [`Step`].
///
/// It is a type of its own rather than more variants of [`Step`], so the direction of a walk is
/// part of its plan's type and a plan of the other direction does not compile. A teardown takes no
/// parent step: it leaves a multiplexer as it found it, since a parent is the board's choice and
/// not a device's state.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[non_exhaustive]
pub enum TearDownStep<D> {
    /// **Clear [`CLOCK_ENABLE`] in the domain's word for this clock**, every other bit as found,
    /// then read the word back. A word that still reads enabled stops the walk, as a clock whose
    /// gate did not take its write.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[doc(alias = "gate")]
    DisableClock(ClockId<D>),
    /// **Set this reset's bit in the domain's assert word**, then wait for its status bit to read
    /// as asserted (not [`is_deasserted`]): the step that holds a device in reset. A line that never
    /// reads asserted within the walk's bound stops the walk.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    AssertReset(ResetId<D>),
}

/// **A teardown plan of the domain `D`**: its steps, in order, every one of them a
/// [`TearDownStep`] of `D`.
///
/// It has the shape of [`Plan`], and the domain is part of its type in the same way. The
/// direction is part of it too: a [`Plan`] is not a teardown plan.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{ResetId, SystemTopGroup, TearDownPlan, TearDownStep, ENTROPY_TEAR_DOWN};
///
/// let plan: TearDownPlan<'_, SystemTopGroup> = ENTROPY_TEAR_DOWN;
/// assert_eq!(plan.steps()[0], TearDownStep::AssertReset(ResetId::new(3)));
/// ```
///
/// A bring-up plan does not take a device down:
///
/// ```compile_fail,E0308
/// use jh7110_clock_and_reset::{tear_down, RegisterAccess, SystemTopGroup, ENTROPY_BRING_UP, SYSTEM_TOP_GROUP};
/// # struct Window;
/// # impl RegisterAccess<SystemTopGroup> for Window { fn read(&mut self, _: u32) -> u32 { 0 } fn write(&mut self, _: u32, _: u32) {} }
///
/// let _ = tear_down(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut Window, 1000);
/// ```
///
/// Nor does a teardown plan bring one up:
///
/// ```compile_fail,E0308
/// use jh7110_clock_and_reset::{bring_up, RegisterAccess, SystemTopGroup, ENTROPY_TEAR_DOWN, SYSTEM_TOP_GROUP};
/// # struct Window;
/// # impl RegisterAccess<SystemTopGroup> for Window { fn read(&mut self, _: u32) -> u32 { 0 } fn write(&mut self, _: u32, _: u32) {} }
///
/// let _ = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_TEAR_DOWN, &mut Window, 1000);
/// ```
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
pub struct TearDownPlan<'a, D> {
    steps: &'a [TearDownStep<D>],
}

impl<'a, D> TearDownPlan<'a, D> {
    /// A teardown plan of these steps, walked in slice order.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn new(steps: &'a [TearDownStep<D>]) -> Self {
        TearDownPlan { steps }
    }

    /// The steps, in the order to take them.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn steps(&self) -> &'a [TearDownStep<D>] {
        self.steps
    }
}

// The marker types have no values, so these traits are written by hand rather than derived, as
// they are for `Step` and `Plan`.

impl<D> Clone for TearDownStep<D> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D> Copy for TearDownStep<D> {}

impl<D> PartialEq for TearDownStep<D> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (TearDownStep::DisableClock(a), TearDownStep::DisableClock(b)) => a == b,
            (TearDownStep::AssertReset(a), TearDownStep::AssertReset(b)) => a == b,
            _ => false,
        }
    }
}

impl<D> Eq for TearDownStep<D> {}

impl<D> core::hash::Hash for TearDownStep<D> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        core::mem::discriminant(self).hash(state);
        match self {
            TearDownStep::DisableClock(clock) => clock.hash(state),
            TearDownStep::AssertReset(reset) => reset.hash(state),
        }
    }
}

impl<D> core::fmt::Debug for TearDownStep<D> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            TearDownStep::DisableClock(clock) => {
                f.debug_tuple("DisableClock").field(clock).finish()
            }
            TearDownStep::AssertReset(reset) => f.debug_tuple("AssertReset").field(reset).finish(),
        }
    }
}

impl<D> Clone for TearDownPlan<'_, D> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D> Copy for TearDownPlan<'_, D> {}

impl<D> PartialEq for TearDownPlan<'_, D> {
    fn eq(&self, other: &Self) -> bool {
        self.steps == other.steps
    }
}

impl<D> Eq for TearDownPlan<'_, D> {}

impl<D> core::hash::Hash for TearDownPlan<'_, D> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.steps.hash(state);
    }
}

impl<D> core::fmt::Debug for TearDownPlan<'_, D> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("TearDownPlan").field(&self.steps).finish()
    }
}

/// **What takes the TRNG down again**: [`ENTROPY_BRING_UP`]'s steps in reverse, with each clock
/// gated and its reset asserted. The reset is asserted before either clock is gated, so the device
/// is held in reset while its clocks stop, the reverse of bring-up.
///
/// **The reset and both clocks are shared.** The reset also resets the crypto engine and the
/// `PL080` direct memory access (DMA) engine at `0x1600_8000` (see
/// [`SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS`]). The upstream tree names
/// both clocks in the crypto engine's node too, and the security bus clock in the DMA engine's, so
/// gating them stops those devices as the reset does. This plan is safe only for a caller that owns
/// every device on the line and on both clocks, or that has stopped them. A caller that owns only
/// the TRNG must not walk it; the crate offers no narrower teardown for a line and clocks the chip
/// gives no narrower form.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{
///     ClockId, ResetId, TearDownStep, ENTROPY_TEAR_DOWN,
/// };
///
/// assert_eq!(
///     ENTROPY_TEAR_DOWN.steps(),
///     [
///         TearDownStep::AssertReset(ResetId::new(3)),
///         TearDownStep::DisableClock(ClockId::new(16)),
///         TearDownStep::DisableClock(ClockId::new(15)),
///     ]
/// );
/// ```
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "tear down")]
pub const ENTROPY_TEAR_DOWN: TearDownPlan<'static, SystemTopGroup> = TearDownPlan::new(&[
    TearDownStep::AssertReset(SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS),
    TearDownStep::DisableClock(
        SYSTEM_TOP_GROUP_CLOCK_SECURITY_MISCELLANEOUS_ADVANCED_HIGH_PERFORMANCE_BUS,
    ),
    TearDownStep::DisableClock(SYSTEM_TOP_GROUP_CLOCK_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS),
]);

/// **What takes the PMIC bus down again**: [`POWER_MANAGEMENT_CHIP_BUS_BRING_UP`]'s steps in
/// reverse, the reset asserted before the clock is gated.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "tear down")]
pub const POWER_MANAGEMENT_CHIP_BUS_TEAR_DOWN: TearDownPlan<'static, System> =
    TearDownPlan::new(&[
        TearDownStep::AssertReset(SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_5_ADVANCED_PERIPHERAL_BUS),
        TearDownStep::DisableClock(SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_5_ADVANCED_PERIPHERAL_BUS),
    ]);

/// **What takes each SD/MMC controller down again**, slot 0 (the eMMC socket) then slot 1 (the
/// microSD slot): [`SD_IO_BRING_UP`]'s steps in reverse, each reset asserted before its clocks are
/// gated. A caller that walked a slot's bring-up can walk its teardown and leave the controller as
/// it found it.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "sdio")]
#[doc(alias = "tear down")]
pub const SD_IO_TEAR_DOWN: [TearDownPlan<'static, System>; 2] = [
    TearDownPlan::new(&[
        TearDownStep::AssertReset(SYSTEM_RESET_SD_IO_0_ADVANCED_HIGH_PERFORMANCE_BUS),
        TearDownStep::DisableClock(SYSTEM_CLOCK_SD_IO_0_SD_CARD),
        TearDownStep::DisableClock(SYSTEM_CLOCK_SD_IO_0_ADVANCED_HIGH_PERFORMANCE_BUS),
    ]),
    TearDownPlan::new(&[
        TearDownStep::AssertReset(SYSTEM_RESET_SD_IO_1_ADVANCED_HIGH_PERFORMANCE_BUS),
        TearDownStep::DisableClock(SYSTEM_CLOCK_SD_IO_1_SD_CARD),
        TearDownStep::DisableClock(SYSTEM_CLOCK_SD_IO_1_ADVANCED_HIGH_PERFORMANCE_BUS),
    ]),
];

/// **What takes each PCI Express port's STG half down again**, port 0 then port 1:
/// [`PCI_EXPRESS_SYSTEM_TOP_GROUP_BRING_UP`]'s steps in reverse, every one of the port's six resets
/// asserted before any of its three clocks is gated.
///
/// It leaves the STG bus on. [`PCI_EXPRESS_SYSTEM_BRING_UP`]'s bus clock and reset are the
/// network-on-chip port into the whole STG domain: the other port, the TRNG, the crypto engine, its
/// DMA engine and the STG domain's own clock and reset words sit behind it, and the upstream Linux
/// driver marks the clock critical so that it is never gated. A bus every STG device shares is not
/// one device's to turn off, so the crate has no teardown plan for it.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "pcie")]
#[doc(alias = "stg")]
#[doc(alias = "tear down")]
pub const PCI_EXPRESS_SYSTEM_TOP_GROUP_TEAR_DOWN: [TearDownPlan<'static, SystemTopGroup>; 2] = [
    TearDownPlan::new(&PCI_EXPRESS_PORT_0_TEAR_DOWN_STEPS),
    TearDownPlan::new(&PCI_EXPRESS_PORT_1_TEAR_DOWN_STEPS),
];

/// **What takes `gmac1` down again**: [`GMAC1_BRING_UP`]'s steps in reverse, both resets asserted
/// before any clock is gated. It is wholly in the SYS domain, so it is one [`TearDownPlan`]. The
/// transmit parent is not a step, so a plan built with [`Gmac1BringUp::with_transmit_parent`] tears
/// down the same way. This plan has not run on a board.
///
/// Name: provisional (2026-12-27, lane/gmac1-audio-pwmdac-teardown).
#[doc(alias = "gmac1")]
#[doc(alias = "tear down")]
pub const GMAC1_TEAR_DOWN: TearDownPlan<'static, System> = TearDownPlan::new(&[
    TearDownStep::AssertReset(SYSTEM_RESET_GMAC1_ADVANCED_HIGH_PERFORMANCE_BUS),
    TearDownStep::AssertReset(SYSTEM_RESET_GMAC1_ADVANCED_EXTENSIBLE_INTERFACE),
    TearDownStep::DisableClock(SYSTEM_CLOCK_GMAC1_TRANSMIT),
    TearDownStep::DisableClock(SYSTEM_CLOCK_GMAC1_ADVANCED_HIGH_PERFORMANCE_BUS),
    TearDownStep::DisableClock(SYSTEM_CLOCK_GMAC1_ADVANCED_EXTENSIBLE_INTERFACE),
    TearDownStep::DisableClock(SYSTEM_CLOCK_GMAC1_PRECISION_TIME_PROTOCOL),
    TearDownStep::DisableClock(SYSTEM_CLOCK_GMAC1_GIGABIT_TRANSMIT),
]);

/// **What takes the pulse-width-modulation audio converter down again**:
/// [`PULSE_WIDTH_MODULATION_DIGITAL_TO_ANALOG_CONVERTER_BRING_UP`]'s steps in reverse, the reset
/// asserted before either clock is gated. This plan has not run on a board.
///
/// Name: provisional (2026-12-27, lane/gmac1-audio-pwmdac-teardown).
#[doc(alias = "pwmdac")]
#[doc(alias = "tear down")]
pub const PULSE_WIDTH_MODULATION_DIGITAL_TO_ANALOG_CONVERTER_TEAR_DOWN: TearDownPlan<
    'static,
    System,
> = TearDownPlan::new(&[
    TearDownStep::AssertReset(ResetId::new(96)),
    TearDownStep::DisableClock(ClockId::new(158)),
    TearDownStep::DisableClock(ClockId::new(157)),
]);

/// **What takes the DMA engine down again**: [`AUDIO_DIRECT_MEMORY_ACCESS_BRING_UP`]'s steps in
/// reverse, both resets asserted before either clock is gated. A caller must have stopped the
/// engine's channels. This plan has not run on a board.
///
/// Name: provisional (2026-12-27, lane/gmac1-audio-pwmdac-teardown).
#[doc(alias = "dma")]
#[doc(alias = "tear down")]
pub const AUDIO_DIRECT_MEMORY_ACCESS_TEAR_DOWN: TearDownPlan<'static, SystemTopGroup> =
    TearDownPlan::new(&[
        TearDownStep::AssertReset(ResetId::new(6)),
        TearDownStep::AssertReset(ResetId::new(5)),
        TearDownStep::DisableClock(ClockId::new(28)),
        TearDownStep::DisableClock(ClockId::new(27)),
    ]);

/// Port 0's STG teardown steps, a named constant so that a plan can borrow it for good.
const PCI_EXPRESS_PORT_0_TEAR_DOWN_STEPS: [TearDownStep<SystemTopGroup>; 9] =
    port_tear_down_steps(0);
/// Port 1's STG teardown steps.
const PCI_EXPRESS_PORT_1_TEAR_DOWN_STEPS: [TearDownStep<SystemTopGroup>; 9] =
    port_tear_down_steps(1);

/// Port `port`'s STG teardown steps, built from the two tables so a plan cannot name the other
/// port's ids.
pub(crate) const fn port_tear_down_steps(port: usize) -> [TearDownStep<SystemTopGroup>; 9] {
    let clocks = SYSTEM_TOP_GROUP_CLOCKS_PCI_EXPRESS[port];
    let resets = SYSTEM_TOP_GROUP_RESETS_PCI_EXPRESS[port];
    [
        TearDownStep::AssertReset(resets[5]),
        TearDownStep::AssertReset(resets[4]),
        TearDownStep::AssertReset(resets[3]),
        TearDownStep::AssertReset(resets[2]),
        TearDownStep::AssertReset(resets[1]),
        TearDownStep::AssertReset(resets[0]),
        TearDownStep::DisableClock(clocks[2]),
        TearDownStep::DisableClock(clocks[1]),
        TearDownStep::DisableClock(clocks[0]),
    ]
}

/// **What takes the ISP controller's SYS parent half down again**:
/// [`IMAGE_SIGNAL_PROCESSOR_SYSTEM_BRING_UP`]'s steps in reverse, every reset asserted before any
/// clock is gated, with one step left out: the network-on-chip port's reset stays released. On a
/// VisionFive 2 the hart stalled at the write that asserts it, and only a watchdog reset recovered
/// the board (one run). The port's clock is still gated. Linux's ISP clock driver gates its clocks
/// on suspend and asserts no reset (\[linux-jh7110-isp\]). Walk [`MIPI_CAMERA_SERIAL_INTERFACE_2_RECEIVER_TEAR_DOWN`] first, so the camera
/// receiver is held in reset before its parent clocks stop.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "ispcrg")]
#[doc(alias = "tear down")]
pub const IMAGE_SIGNAL_PROCESSOR_SYSTEM_TEAR_DOWN: TearDownPlan<'static, System> =
    TearDownPlan::new(&[
        TearDownStep::AssertReset(
            SYSTEM_RESET_IMAGE_SIGNAL_PROCESSOR_TOP_ADVANCED_EXTENSIBLE_INTERFACE,
        ),
        TearDownStep::AssertReset(SYSTEM_RESET_IMAGE_SIGNAL_PROCESSOR_TOP),
        TearDownStep::DisableClock(
            SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_IMAGE_SIGNAL_PROCESSOR_ADVANCED_EXTENSIBLE_INTERFACE,
        ),
        TearDownStep::DisableClock(
            SYSTEM_CLOCK_IMAGE_SIGNAL_PROCESSOR_TOP_ADVANCED_EXTENSIBLE_INTERFACE,
        ),
        TearDownStep::DisableClock(SYSTEM_CLOCK_IMAGE_SIGNAL_PROCESSOR_TOP_CORE),
    ]);

/// **What takes the VOUT controller's SYS parent half down again**:
/// [`VIDEO_OUTPUT_SYSTEM_BRING_UP`]'s steps in reverse, every reset asserted before any clock is
/// gated. Walk [`DISPLAY_CONTROLLER_TEAR_DOWN`] first, so the display controller is held in reset
/// before its parent clocks stop.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "voutcrg")]
#[doc(alias = "tear down")]
pub const VIDEO_OUTPUT_SYSTEM_TEAR_DOWN: TearDownPlan<'static, System> = TearDownPlan::new(&[
    TearDownStep::AssertReset(SYSTEM_RESET_VIDEO_OUTPUT_TOP_SOURCE),
    TearDownStep::AssertReset(
        SYSTEM_RESET_NETWORK_ON_CHIP_BUS_DISPLAY_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
    TearDownStep::DisableClock(
        SYSTEM_CLOCK_VIDEO_OUTPUT_TOP_HIGH_DEFINITION_MULTIMEDIA_INTERFACE_TRANSMIT_0_MASTER_CLOCK,
    ),
    TearDownStep::DisableClock(SYSTEM_CLOCK_VIDEO_OUTPUT_TOP_ADVANCED_EXTENSIBLE_INTERFACE),
    TearDownStep::DisableClock(SYSTEM_CLOCK_VIDEO_OUTPUT_TOP_ADVANCED_HIGH_PERFORMANCE_BUS),
    TearDownStep::DisableClock(
        SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_DISPLAY_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
    TearDownStep::DisableClock(SYSTEM_CLOCK_VIDEO_OUTPUT_SOURCE),
]);

/// **What takes the MIPI camera serial interface 2 receiver down again**:
/// [`MIPI_CAMERA_SERIAL_INTERFACE_2_RECEIVER_BRING_UP`]'s steps in reverse, every reset asserted
/// before any clock is gated. A caller walks [`IMAGE_SIGNAL_PROCESSOR_SYSTEM_BRING_UP`] first and
/// turns on `JH7110_PD_ISP` before the bring-up plan; it walks this teardown and then
/// [`IMAGE_SIGNAL_PROCESSOR_SYSTEM_TEAR_DOWN`] to take the whole camera pipeline down.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "csi2rx")]
#[doc(alias = "MIPI CSI-2")]
#[doc(alias = "tear down")]
pub const MIPI_CAMERA_SERIAL_INTERFACE_2_RECEIVER_TEAR_DOWN: TearDownPlan<
    'static,
    ImageSignalProcessor,
> = TearDownPlan::new(&[
    TearDownStep::AssertReset(IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_PIXEL_INTERFACE_3),
    TearDownStep::AssertReset(IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_PIXEL_INTERFACE_2),
    TearDownStep::AssertReset(IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_PIXEL_INTERFACE_1),
    TearDownStep::AssertReset(IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_PIXEL_INTERFACE_0),
    TearDownStep::AssertReset(IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_ADVANCED_PERIPHERAL_BUS),
    TearDownStep::AssertReset(IMAGE_SIGNAL_PROCESSOR_RESET_VIDEO_INPUT_SYSTEM),
    TearDownStep::DisableClock(IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_ADVANCED_PERIPHERAL_BUS),
    TearDownStep::DisableClock(IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_PIXEL_INTERFACE_3),
    TearDownStep::DisableClock(IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_PIXEL_INTERFACE_2),
    TearDownStep::DisableClock(IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_PIXEL_INTERFACE_1),
    TearDownStep::DisableClock(IMAGE_SIGNAL_PROCESSOR_CLOCK_VIDEO_INPUT_PIXEL_INTERFACE_0),
]);

/// **What takes the DC8200 display controller down again**:
/// [`DISPLAY_CONTROLLER_BRING_UP`]'s steps in reverse, every reset asserted before any clock is
/// gated. A caller walks [`VIDEO_OUTPUT_SYSTEM_BRING_UP`] first and turns on `JH7110_PD_VOUT`
/// before the bring-up plan; it walks this teardown and then [`VIDEO_OUTPUT_SYSTEM_TEAR_DOWN`] to
/// take the whole display pipeline down.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "dc8200")]
#[doc(alias = "display controller")]
#[doc(alias = "tear down")]
pub const DISPLAY_CONTROLLER_TEAR_DOWN: TearDownPlan<'static, VideoOutput> = TearDownPlan::new(&[
    TearDownStep::AssertReset(VIDEO_OUTPUT_RESET_DC8200_CORE),
    TearDownStep::AssertReset(VIDEO_OUTPUT_RESET_DC8200_ADVANCED_HIGH_PERFORMANCE_BUS),
    TearDownStep::AssertReset(VIDEO_OUTPUT_RESET_DC8200_ADVANCED_EXTENSIBLE_INTERFACE),
    TearDownStep::DisableClock(VIDEO_OUTPUT_CLOCK_DC8200_PIXEL_1),
    TearDownStep::DisableClock(VIDEO_OUTPUT_CLOCK_DC8200_PIXEL_0),
    TearDownStep::DisableClock(VIDEO_OUTPUT_CLOCK_DC8200_ADVANCED_HIGH_PERFORMANCE_BUS),
    TearDownStep::DisableClock(VIDEO_OUTPUT_CLOCK_DC8200_CORE),
    TearDownStep::DisableClock(VIDEO_OUTPUT_CLOCK_DC8200_ADVANCED_EXTENSIBLE_INTERFACE),
]);

/// **What takes `gmac0` down again**: [`GMAC0_BRING_UP`]'s steps in reverse, each reset asserted
/// before any clock is gated. It spans the same two domains, so it is two [`TearDownPlan`]s, the
/// always-on one first, and [`tear_down_gmac0`](crate::tear_down_gmac0) walks each through its own
/// domain's window.
///
/// The order is:
///
/// 1. [`always_on`](Self::always_on): both always-on resets, the `ahb` reset first and the
///    `stmmaceth` reset second, the reverse of the order bring-up releases them; then the three
///    always-on clocks, `tx`, `pclk` and `stmmaceth`, in reverse.
/// 2. [`system`](Self::system): the three SYS clocks, `ptp_ref`, `gtx` and `gtxclk`, in reverse.
///
/// The transmit parent is not a step: a teardown leaves the multiplexer as it found it, since a
/// parent is the board's choice and not a device's state. A plan built with
/// [`Gmac0BringUp::with_transmit_parent`] therefore tears down the same way as [`GMAC0_BRING_UP`].
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{TearDownStep, GMAC0_TEAR_DOWN};
///
/// // The always-on plan opens with the two resets, and the SYS plan holds only gates.
/// let always_on = GMAC0_TEAR_DOWN.always_on();
/// assert!(matches!(always_on.steps()[0], TearDownStep::AssertReset(_)));
/// assert!(matches!(always_on.steps()[1], TearDownStep::AssertReset(_)));
/// assert_eq!(always_on.steps().len(), 5);
/// assert!(
///     GMAC0_TEAR_DOWN
///         .system()
///         .steps()
///         .iter()
///         .all(|step| matches!(step, TearDownStep::DisableClock(_)))
/// );
/// ```
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Gmac0TearDown {
    always_on: TearDownPlan<'static, AlwaysOn>,
    system: TearDownPlan<'static, System>,
}

impl Gmac0TearDown {
    /// **The always-on half, walked first**: the two resets, then the three clocks.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn always_on(&self) -> TearDownPlan<'static, AlwaysOn> {
        self.always_on
    }

    /// **The SYS half, walked after the always-on half**: the three SYS clocks.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn system(&self) -> TearDownPlan<'static, System> {
        self.system
    }
}

/// `gmac0`'s always-on teardown steps.
const GMAC0_ALWAYS_ON_TEAR_DOWN_STEPS: [TearDownStep<AlwaysOn>; 5] = [
    // `JH7110_AONRST_GMAC0_AHB` (1), the node's `ahb` reset.
    TearDownStep::AssertReset(ALWAYS_ON_RESET_GMAC0_ADVANCED_HIGH_PERFORMANCE_BUS),
    // `JH7110_AONRST_GMAC0_AXI` (0), the node's `stmmaceth` reset.
    TearDownStep::AssertReset(ALWAYS_ON_RESET_GMAC0_ADVANCED_EXTENSIBLE_INTERFACE),
    // `JH7110_AONCLK_GMAC0_TX` (5), the node's `tx`.
    TearDownStep::DisableClock(ALWAYS_ON_CLOCK_GMAC0_TRANSMIT),
    // `JH7110_AONCLK_GMAC0_AHB` (2), the node's `pclk`.
    TearDownStep::DisableClock(ALWAYS_ON_CLOCK_GMAC0_ADVANCED_HIGH_PERFORMANCE_BUS),
    // `JH7110_AONCLK_GMAC0_AXI` (3), the node's `stmmaceth`.
    TearDownStep::DisableClock(ALWAYS_ON_CLOCK_GMAC0_ADVANCED_EXTENSIBLE_INTERFACE),
];

/// `gmac0`'s SYS teardown steps.
const GMAC0_SYSTEM_TEAR_DOWN_STEPS: [TearDownStep<System>; 3] = [
    // `JH7110_SYSCLK_GMAC0_PTP` (109), the node's `ptp_ref`.
    TearDownStep::DisableClock(SYSTEM_CLOCK_GMAC0_PRECISION_TIME_PROTOCOL),
    // `JH7110_SYSCLK_GMAC0_GTXC` (111), the node's `gtx`.
    TearDownStep::DisableClock(SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT),
    // `JH7110_SYSCLK_GMAC0_GTXCLK` (108), the parent of `gtxc`.
    TearDownStep::DisableClock(SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT_SOURCE),
];

/// **`gmac0`'s teardown as the chip gives it**; see [`Gmac0TearDown`].
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "gmac0")]
#[doc(alias = "tear down")]
pub const GMAC0_TEAR_DOWN: Gmac0TearDown = Gmac0TearDown {
    always_on: TearDownPlan::new(&GMAC0_ALWAYS_ON_TEAR_DOWN_STEPS),
    system: TearDownPlan::new(&GMAC0_SYSTEM_TEAR_DOWN_STEPS),
};
