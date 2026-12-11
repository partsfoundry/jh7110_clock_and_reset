//! **The teardown plans**: one for each fixed bring-up plan, in the reverse order, so that a
//! teardown asserts every reset before it gates a clock.
//!
//! A plan of one domain is a [`Plan`]; the Ethernet controller's spans two, so it is a
//! [`Gmac0TearDown`]. The walks that carry them out are [`tear_down`](crate::tear_down) and
//! [`tear_down_gmac0`](crate::tear_down_gmac0).

use crate::*;

/// **What takes the TRNG down again**: [`ENTROPY_BRING_UP`]'s steps in reverse, with each clock
/// gated and its reset asserted. The reset is asserted before either clock is gated, so the device
/// is held in reset while its clocks stop, the reverse of bring-up.
///
/// **The reset is shared.** It also resets the crypto engine and the `PL080` direct memory access
/// (DMA) engine at `0x1600_8000` (see
/// [`SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS`]), so this plan is safe only
/// for a caller that owns every device on the line, or that has stopped them. A caller that owns
/// only the TRNG must not walk it; the crate offers no narrower teardown for a line the chip gives
/// no narrower reset.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{
///     ClockId, ResetId, Step, ENTROPY_TEAR_DOWN,
/// };
///
/// assert_eq!(
///     ENTROPY_TEAR_DOWN.steps(),
///     [
///         Step::AssertReset(ResetId::new(3)),
///         Step::GateClock(ClockId::new(16)),
///         Step::GateClock(ClockId::new(15)),
///     ]
/// );
/// ```
#[doc(alias = "tear down")]
pub const ENTROPY_TEAR_DOWN: Plan<'static, SystemTopGroup> = Plan::new(&[
    Step::AssertReset(SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS),
    Step::GateClock(STGCLK_SECURITY_MISC_AHB),
    Step::GateClock(STGCLK_SECURITY_AHB),
]);

/// **What takes the PMIC bus down again**: [`POWER_MANAGEMENT_CHIP_BUS_BRING_UP`]'s steps in
/// reverse, the reset asserted before the clock is gated.
#[doc(alias = "tear down")]
pub const POWER_MANAGEMENT_CHIP_BUS_TEAR_DOWN: Plan<'static, System> = Plan::new(&[
    Step::AssertReset(SYSRST_I2C5_APB),
    Step::GateClock(SYSCLK_I2C5_APB),
]);

/// **What takes each SD/MMC controller down again**, slot 0 (the eMMC socket) then slot 1 (the
/// microSD slot): [`SD_IO_BRING_UP`]'s steps in reverse, each reset asserted before its clocks are
/// gated. A caller that walked a slot's bring-up can walk its teardown and leave the controller as
/// it found it.
#[doc(alias = "sdio")]
#[doc(alias = "tear down")]
pub const SD_IO_TEAR_DOWN: [Plan<'static, System>; 2] = [
    Plan::new(&[
        Step::AssertReset(SYSTEM_RESET_SD_IO_0_ADVANCED_HIGH_PERFORMANCE_BUS),
        Step::GateClock(SYSTEM_CLOCK_SD_IO_0_SD_CARD),
        Step::GateClock(SYSTEM_CLOCK_SD_IO_0_ADVANCED_HIGH_PERFORMANCE_BUS),
    ]),
    Plan::new(&[
        Step::AssertReset(SYSTEM_RESET_SD_IO_1_ADVANCED_HIGH_PERFORMANCE_BUS),
        Step::GateClock(SYSTEM_CLOCK_SD_IO_1_SD_CARD),
        Step::GateClock(SYSTEM_CLOCK_SD_IO_1_ADVANCED_HIGH_PERFORMANCE_BUS),
    ]),
];

/// **What takes either PCI Express port's SYS half down again**: the STG bus reset asserted before
/// the STG bus clock is gated, the reverse of [`PCI_EXPRESS_SYSTEM_BRING_UP`]. Walk it after
/// [`PCI_EXPRESS_SYSTEM_TOP_GROUP_TEAR_DOWN`], whose words sit behind that bus.
#[doc(alias = "pcie")]
#[doc(alias = "tear down")]
pub const PCI_EXPRESS_SYSTEM_TEAR_DOWN: Plan<'static, System> = Plan::new(&[
    Step::AssertReset(SYSTEM_RESET_SYSTEM_TOP_GROUP_BUS),
    Step::GateClock(SYSTEM_CLOCK_SYSTEM_TOP_GROUP_BUS),
]);

/// **What takes each PCI Express port's STG half down again**, port 0 then port 1:
/// [`PCI_EXPRESS_SYSTEM_TOP_GROUP_BRING_UP`]'s steps in reverse, every one of the port's six resets
/// asserted before any of its three clocks is gated. Walk it before
/// [`PCI_EXPRESS_SYSTEM_TEAR_DOWN`], whose words are behind the STG bus.
#[doc(alias = "pcie")]
#[doc(alias = "stg")]
#[doc(alias = "tear down")]
pub const PCI_EXPRESS_SYSTEM_TOP_GROUP_TEAR_DOWN: [Plan<'static, SystemTopGroup>; 2] = [
    Plan::new(&PCI_EXPRESS_PORT_0_TEAR_DOWN_STEPS),
    Plan::new(&PCI_EXPRESS_PORT_1_TEAR_DOWN_STEPS),
];

/// Port 0's STG teardown steps, a named constant so that a plan can borrow it for good.
const PCI_EXPRESS_PORT_0_TEAR_DOWN_STEPS: [Step<SystemTopGroup>; 9] = port_tear_down_steps(0);
/// Port 1's STG teardown steps.
const PCI_EXPRESS_PORT_1_TEAR_DOWN_STEPS: [Step<SystemTopGroup>; 9] = port_tear_down_steps(1);

/// Port `port`'s STG teardown steps, built from the two tables so a plan cannot name the other
/// port's ids.
pub(crate) const fn port_tear_down_steps(port: usize) -> [Step<SystemTopGroup>; 9] {
    let clocks = SYSTEM_TOP_GROUP_CLOCKS_PCI_EXPRESS[port];
    let resets = SYSTEM_TOP_GROUP_RESETS_PCI_EXPRESS[port];
    [
        Step::AssertReset(resets[5]),
        Step::AssertReset(resets[4]),
        Step::AssertReset(resets[3]),
        Step::AssertReset(resets[2]),
        Step::AssertReset(resets[1]),
        Step::AssertReset(resets[0]),
        Step::GateClock(clocks[2]),
        Step::GateClock(clocks[1]),
        Step::GateClock(clocks[0]),
    ]
}

/// **What takes `gmac0` down again**: [`GMAC0_BRING_UP`]'s steps in reverse, each reset asserted
/// before any clock is gated. It spans the same two domains, so it is not one [`Plan`]: each step
/// is a [`Gmac0Step`] tagged with its domain, and [`tear_down_gmac0`] hands it to that domain's
/// window.
///
/// The order is:
///
/// 1. Both always-on resets, the `ahb` reset first and the `stmmaceth` reset second, the reverse
///    of the order bring-up releases them.
/// 2. The three always-on clocks, `tx`, `pclk` and `stmmaceth`, in reverse.
/// 3. The three SYS clocks, `ptp_ref`, `gtx` and `gtxclk`, in reverse.
///
/// The transmit parent is not a step: a teardown leaves the multiplexer as it found it, since a
/// parent is the board's choice and not a device's state. A plan built with
/// [`Gmac0BringUp::with_transmit_parent`] therefore tears down the same way as [`GMAC0_BRING_UP`].
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{Gmac0Step, GMAC0_TEAR_DOWN};
///
/// // The first two steps are the always-on resets, and every step after them is a gate.
/// let mut steps = GMAC0_TEAR_DOWN.steps();
/// assert!(matches!(steps.next(), Some(Gmac0Step::AlwaysOn(_))));
/// assert!(matches!(steps.next(), Some(Gmac0Step::AlwaysOn(_))));
/// assert!(matches!(steps.next(), Some(Gmac0Step::AlwaysOn(_))));
/// assert!(matches!(steps.last(), Some(Gmac0Step::System(_))));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Gmac0TearDown {
    /// `JH7110_AONRST_GMAC0_AHB` (1), the node's `ahb` reset.
    assert_advanced_high_performance_bus: Step<AlwaysOn>,
    /// `JH7110_AONRST_GMAC0_AXI` (0), the node's `stmmaceth` reset.
    assert_advanced_extensible_interface: Step<AlwaysOn>,
    /// `JH7110_AONCLK_GMAC0_TX` (5), the node's `tx`.
    gate_transmit: Step<AlwaysOn>,
    /// `JH7110_AONCLK_GMAC0_AHB` (2), the node's `pclk`.
    gate_advanced_high_performance_bus: Step<AlwaysOn>,
    /// `JH7110_AONCLK_GMAC0_AXI` (3), the node's `stmmaceth`.
    gate_advanced_extensible_interface: Step<AlwaysOn>,
    /// `JH7110_SYSCLK_GMAC0_PTP` (109), the node's `ptp_ref`.
    gate_precision_time_protocol: Step<System>,
    /// `JH7110_SYSCLK_GMAC0_GTXC` (111), the node's `gtx`.
    gate_gigabit_transmit: Step<System>,
    /// `JH7110_SYSCLK_GMAC0_GTXCLK` (108), the parent of `gtxc`.
    gate_gigabit_transmit_source: Step<System>,
}

impl Gmac0TearDown {
    /// **The steps in the order to take them**, each tagged with its domain: the two always-on
    /// resets, the three always-on clocks, then the three SYS clocks. A walker takes each in turn.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{Gmac0Step, GMAC0_TEAR_DOWN};
    ///
    /// assert_eq!(GMAC0_TEAR_DOWN.steps().count(), 8);
    /// assert!(matches!(
    ///     GMAC0_TEAR_DOWN.steps().next(),
    ///     Some(Gmac0Step::AlwaysOn(_))
    /// ));
    /// ```
    pub fn steps(&self) -> impl Iterator<Item = Gmac0Step> + use<> {
        [
            Some(Gmac0Step::AlwaysOn(
                self.assert_advanced_high_performance_bus,
            )),
            Some(Gmac0Step::AlwaysOn(
                self.assert_advanced_extensible_interface,
            )),
            Some(Gmac0Step::AlwaysOn(self.gate_transmit)),
            Some(Gmac0Step::AlwaysOn(self.gate_advanced_high_performance_bus)),
            Some(Gmac0Step::AlwaysOn(self.gate_advanced_extensible_interface)),
            Some(Gmac0Step::System(self.gate_precision_time_protocol)),
            Some(Gmac0Step::System(self.gate_gigabit_transmit)),
            Some(Gmac0Step::System(self.gate_gigabit_transmit_source)),
        ]
        .into_iter()
        .flatten()
    }
}

/// **`gmac0`'s teardown steps as the chip gives them**; see [`Gmac0TearDown`].
#[doc(alias = "gmac0")]
#[doc(alias = "tear down")]
pub const GMAC0_TEAR_DOWN: Gmac0TearDown = Gmac0TearDown {
    assert_advanced_high_performance_bus: Step::AssertReset(
        ALWAYS_ON_RESET_GMAC0_ADVANCED_HIGH_PERFORMANCE_BUS,
    ),
    assert_advanced_extensible_interface: Step::AssertReset(
        ALWAYS_ON_RESET_GMAC0_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
    gate_transmit: Step::GateClock(ALWAYS_ON_CLOCK_GMAC0_TRANSMIT),
    gate_advanced_high_performance_bus: Step::GateClock(
        ALWAYS_ON_CLOCK_GMAC0_ADVANCED_HIGH_PERFORMANCE_BUS,
    ),
    gate_advanced_extensible_interface: Step::GateClock(
        ALWAYS_ON_CLOCK_GMAC0_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
    gate_precision_time_protocol: Step::GateClock(SYSCLK_GMAC0_PTP),
    gate_gigabit_transmit: Step::GateClock(SYSCLK_GMAC0_GTXC),
    gate_gigabit_transmit_source: Step::GateClock(SYSCLK_GMAC0_GTXCLK),
};
