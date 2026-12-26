//! The Ethernet controller's two-domain bring-up plan and its transmit-parent reader.

use crate::*;

/// **What `gmac0`, the first Ethernet controller, needs before its registers answer**: steps over
/// two domains, in the order [`Gmac0BringUp::steps`] gives.
///
/// It spans two domains, so it is not one [`Plan`]: each step is a [`Gmac0Step`] tagged with its
/// domain, and a walker hands it to that domain's window. The order:
///
/// 1. The three SYS clocks, with the parent of `gtxc` first because enabling a gate under a gated
///    parent turns nothing on. They are every clock the upstream tree's `gmac0` node names that
///    lives in SYS.
/// 2. The transmit clock's parent, when a tree assigns one. The parent is the board's, not the
///    chip's, so [`GMAC0_BRING_UP`] has no such step. [`gmac0_transmit_parent`] reads a tree's
///    assignment, and [`Gmac0BringUp::with_transmit_parent`] puts it in the plan. It comes before the always-on clocks, since a multiplexer is switched while its
///    gate is still off.
/// 3. The three always-on clocks, then both resets. Every clock before either reset is this
///    crate's own rule, the one every other plan here follows, and the order OpenBSD's
///    `stfrng_attach` and `stfpcie_attach` take. OpenBSD's `dwqe_fdt_attach` differs
///    (\[openbsd-dwqe\]): it enables `stmmaceth` and `pclk`, deasserts both resets, then enables
///    `tx` and `gtx`.
///
/// The fields are private, so the steps and their order are the crate's own, apart from the
/// transmit parent. A walker takes whatever [`Gmac0BringUp::steps`] yields, so a step added later
/// is neither a breaking change nor one the walker skips.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{
///     Gmac0BringUp, GMAC0_BRING_UP, TransmitParent,
/// };
///
/// // A VisionFive 2 v1.3B's choice of parent:
/// const PLAN: Gmac0BringUp = GMAC0_BRING_UP
///     .with_transmit_parent(TransmitParent::ReducedMediaIndependentInterfaceRtx);
/// assert_eq!(PLAN.steps().count(), GMAC0_BRING_UP.steps().count() + 1);
/// ```
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Gmac0BringUp {
    /// `JH7110_SYSCLK_GMAC0_GTXCLK` (108), the parent of `gtxc`.
    enable_gigabit_transmit_source: Step<System>,
    /// `JH7110_SYSCLK_GMAC0_GTXC` (111), the node's `gtx`.
    enable_gigabit_transmit: Step<System>,
    /// `JH7110_SYSCLK_GMAC0_PTP` (109), the node's `ptp_ref`.
    enable_precision_time_protocol: Step<System>,
    /// The transmit clock's parent, a [`Step::SelectParent`] of `JH7110_AONCLK_GMAC0_TX`, or
    /// `None` to leave the multiplexer as it is.
    pub(crate) select_transmit_parent: Option<Step<AlwaysOn>>,
    /// `JH7110_AONCLK_GMAC0_AXI` (3), the node's `stmmaceth`.
    enable_advanced_extensible_interface: Step<AlwaysOn>,
    /// `JH7110_AONCLK_GMAC0_AHB` (2), the node's `pclk`.
    enable_advanced_high_performance_bus: Step<AlwaysOn>,
    /// `JH7110_AONCLK_GMAC0_TX` (5), the node's `tx`.
    ///
    /// Its inverted twin (`gmac0_tx_inv`, index 6) and both receive clocks (7, 8) have no gate to
    /// enable: the manual gives their words (`0x18` to `0x20`) no `clk_icg` bit (\[trm-aon-crg\]),
    /// and FreeBSD registers `gmac0_tx_inv` as an inverter (\[freebsd-jh7110-clk-aon\]), so they
    /// are not steps.
    enable_transmit: Step<AlwaysOn>,
    /// `JH7110_AONRST_GMAC0_AXI` (0), the node's `stmmaceth` reset.
    release_advanced_extensible_interface: Step<AlwaysOn>,
    /// `JH7110_AONRST_GMAC0_AHB` (1), the node's `ahb` reset.
    release_advanced_high_performance_bus: Step<AlwaysOn>,
}

/// **One step of [`Gmac0BringUp`], tagged with its domain**, as [`Gmac0BringUp::steps`] yields
/// it.
///
/// It is exhaustive because the port's steps span exactly these two domains: the silicon gives
/// `gmac0` no clock and no reset in a third. A caller names both arms and needs no wildcard.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gmac0Step {
    /// A step for the SYS window.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    System(Step<System>),
    /// A step for the always-on window.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    AlwaysOn(Step<AlwaysOn>),
}

impl Gmac0BringUp {
    /// **This plan with the board's transmit parent**: `parent`'s step takes its place after the
    /// SYS clocks and before the always-on ones, in place of any the plan held.
    /// [`gmac0_transmit_parent`] reads the parent from a tree.
    ///
    /// The type is the check: a [`TransmitParent`] is one of the multiplexer's two inputs and
    /// nothing else.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{
    ///     GMAC0_BRING_UP, Gmac0Step, TransmitParent,
    /// };
    ///
    /// const PARENT: TransmitParent = TransmitParent::ReducedMediaIndependentInterfaceRtx;
    /// let plan = GMAC0_BRING_UP.with_transmit_parent(PARENT);
    /// assert_eq!(plan.steps().nth(3), Some(Gmac0Step::AlwaysOn(PARENT.step())));
    /// ```
    ///
    /// A SYS step is not a transmit parent:
    ///
    /// ```compile_fail,E0308
    /// use jh7110_clock_and_reset::{GMAC0_BRING_UP, Step, SYSTEM_CLOCK_BUS_ROOT};
    ///
    /// let plan = GMAC0_BRING_UP.with_transmit_parent(Step::EnableClock(SYSTEM_CLOCK_BUS_ROOT));
    /// ```
    ///
    /// Nor is an always-on step that does not select a parent:
    ///
    /// ```compile_fail,E0308
    /// use jh7110_clock_and_reset::{GMAC0_BRING_UP, Gmac0Step};
    ///
    /// // The plan's own last step, a reset release, is an always-on `Step` and no `TransmitParent`.
    /// let Some(Gmac0Step::AlwaysOn(step)) = GMAC0_BRING_UP.steps().last() else { return };
    /// let plan = GMAC0_BRING_UP.with_transmit_parent(step);
    /// ```
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn with_transmit_parent(mut self, parent: TransmitParent) -> Self {
        self.select_transmit_parent = Some(parent.step());
        self
    }

    /// **The steps in the order to take them**, each tagged with its domain: the three SYS
    /// clocks, the transmit parent when the plan holds one, the three always-on clocks and the two
    /// resets. A walker takes each in turn.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{GMAC0_BRING_UP, Gmac0Step};
    ///
    /// // The SYS steps come first, and every step after them is always-on.
    /// let mut steps = GMAC0_BRING_UP.steps();
    /// assert!(matches!(steps.next(), Some(Gmac0Step::System(_))));
    /// assert!(matches!(steps.last(), Some(Gmac0Step::AlwaysOn(_))));
    /// ```
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    pub fn steps(&self) -> impl Iterator<Item = Gmac0Step> + use<> {
        let parent = self.select_transmit_parent.map(Gmac0Step::AlwaysOn);
        [
            Some(Gmac0Step::System(self.enable_gigabit_transmit_source)),
            Some(Gmac0Step::System(self.enable_gigabit_transmit)),
            Some(Gmac0Step::System(self.enable_precision_time_protocol)),
            parent,
            Some(Gmac0Step::AlwaysOn(
                self.enable_advanced_extensible_interface,
            )),
            Some(Gmac0Step::AlwaysOn(
                self.enable_advanced_high_performance_bus,
            )),
            Some(Gmac0Step::AlwaysOn(self.enable_transmit)),
            Some(Gmac0Step::AlwaysOn(
                self.release_advanced_extensible_interface,
            )),
            Some(Gmac0Step::AlwaysOn(
                self.release_advanced_high_performance_bus,
            )),
        ]
        .into_iter()
        .flatten()
    }

    /// The `index`th present step in the order [`Gmac0BringUp::steps`] yields them, counted without
    /// an iterator.
    pub(crate) fn step(&self, index: usize) -> Option<Gmac0Step> {
        let has_parent = self.select_transmit_parent.is_some();
        match index {
            0 => Some(Gmac0Step::System(self.enable_gigabit_transmit_source)),
            1 => Some(Gmac0Step::System(self.enable_gigabit_transmit)),
            2 => Some(Gmac0Step::System(self.enable_precision_time_protocol)),
            3 if has_parent => self.select_transmit_parent.map(Gmac0Step::AlwaysOn),
            3 => Some(Gmac0Step::AlwaysOn(
                self.enable_advanced_extensible_interface,
            )),
            4 if has_parent => Some(Gmac0Step::AlwaysOn(
                self.enable_advanced_extensible_interface,
            )),
            4 => Some(Gmac0Step::AlwaysOn(
                self.enable_advanced_high_performance_bus,
            )),
            5 if has_parent => Some(Gmac0Step::AlwaysOn(
                self.enable_advanced_high_performance_bus,
            )),
            5 => Some(Gmac0Step::AlwaysOn(self.enable_transmit)),
            6 if has_parent => Some(Gmac0Step::AlwaysOn(self.enable_transmit)),
            6 => Some(Gmac0Step::AlwaysOn(
                self.release_advanced_extensible_interface,
            )),
            7 if has_parent => Some(Gmac0Step::AlwaysOn(
                self.release_advanced_extensible_interface,
            )),
            7 => Some(Gmac0Step::AlwaysOn(
                self.release_advanced_high_performance_bus,
            )),
            8 if has_parent => Some(Gmac0Step::AlwaysOn(
                self.release_advanced_high_performance_bus,
            )),
            _ => None,
        }
    }
}

/// **`gmac0`'s steps as the chip gives them**, with no transmit parent; see [`Gmac0BringUp`].
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "gmac0")]
pub const GMAC0_BRING_UP: Gmac0BringUp = Gmac0BringUp {
    enable_gigabit_transmit_source: Step::EnableClock(SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT_SOURCE),
    enable_gigabit_transmit: Step::EnableClock(SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT),
    enable_precision_time_protocol: Step::EnableClock(SYSTEM_CLOCK_GMAC0_PRECISION_TIME_PROTOCOL),
    select_transmit_parent: None,
    enable_advanced_extensible_interface: Step::EnableClock(
        ALWAYS_ON_CLOCK_GMAC0_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
    enable_advanced_high_performance_bus: Step::EnableClock(
        ALWAYS_ON_CLOCK_GMAC0_ADVANCED_HIGH_PERFORMANCE_BUS,
    ),
    enable_transmit: Step::EnableClock(ALWAYS_ON_CLOCK_GMAC0_TRANSMIT),
    release_advanced_extensible_interface: Step::DeassertReset(
        ALWAYS_ON_RESET_GMAC0_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
    release_advanced_high_performance_bus: Step::DeassertReset(
        ALWAYS_ON_RESET_GMAC0_ADVANCED_HIGH_PERFORMANCE_BUS,
    ),
};

/// **One of the two inputs of `gmac0_tx`'s parent multiplexer**, the only values
/// [`Gmac0BringUp::with_transmit_parent`] takes.
///
/// The multiplexer has two inputs, so this type has two values, and a caller cannot make a third:
/// any other always-on step is a compile error where a transmit parent belongs. [`gmac0_transmit_parent`]
/// reads one from a tree, and [`TransmitParent::step`] gives the [`Step::SelectParent`] a walker
/// takes.
///
/// Provisional ruling (2026-12-07 UTC, two-way before the first release): a compile-time type and
/// not a `Result`, as the crate already turns a wrong-domain argument into a compile error.
/// Issue #61 ratified the names on 2026-12-16 (UTC).
///
/// # Examples
///
/// Read the v1.3B tree's `assigned-clocks = <&aoncrg 5>; assigned-clock-parents = <&aoncrg 4>;`,
/// with the always-on controller at phandle 4, and plan with it:
///
/// ```
/// use jh7110_clock_and_reset::{Error, GMAC0_BRING_UP, TransmitParent, gmac0_transmit_parent};
///
/// let clocks = [0, 0, 0, 4, 0, 0, 0, 5];
/// let parents = [0, 0, 0, 4, 0, 0, 0, 4];
/// let provider = |_phandle: u32, name: &[u8]| -> Result<Option<&[u8]>, ()> {
///     Ok(match name {
///         b"compatible" => Some(b"starfive,jh7110-aoncrg\0"),
///         _ => Some(&[0, 0, 0, 1]),
///     })
/// };
/// let parent = gmac0_transmit_parent(Some(&clocks), Some(&parents), provider)?;
/// assert_eq!(parent, Some(TransmitParent::ReducedMediaIndependentInterfaceRtx));
/// let plan = parent.map_or(GMAC0_BRING_UP, |p| GMAC0_BRING_UP.with_transmit_parent(p));
/// assert_eq!(plan.steps().count(), 9);
/// # Ok::<(), Error<()>>(())
/// ```
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransmitParent {
    /// Input 1, `gmac0_rmii_rtx`: `JH7110_AONCLK_GMAC0_RMII_RTX`, the reduced media-independent
    /// interface (RMII) reference clock, which feeds both the transmit and the receive selectors
    /// of Ethernet port 0. No source expands `RTX`, so the name keeps it as written.
    ///
    /// It is the parent the upstream VisionFive 2 v1.3B tree assigns,
    /// `jh7110-starfive-visionfive-2-v1.3b.dts` (\[v1.3b-dts\]):
    ///
    /// ```text
    /// &gmac0 {
    ///     starfive,tx-use-rgmii-clk;
    ///     assigned-clocks = <&aoncrg JH7110_AONCLK_GMAC0_TX>;
    ///     assigned-clock-parents = <&aoncrg JH7110_AONCLK_GMAC0_RMII_RTX>;
    /// };
    /// ```
    ///
    /// [`gmac0_transmit_parent`] answers this parent for that tree. It is the value for a caller
    /// that has no tree to read, and a board whose electrically erasable programmable read-only
    /// memory (EEPROM) reports printed circuit board (PCB) revision `0xb2` is a v1.3B. The v1.2A
    /// board file describes no `gmac0`, so it assigns no parent.
    ///
    /// [v1.3b-dts]: https://github.com/freebsd/freebsd-src/blob/f5f924ebd30937ca3935e2ed65c434a75f05b5ef/sys/contrib/device-tree/src/riscv/starfive/jh7110-starfive-visionfive-2-v1.3b.dts
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[doc(alias = "gmac0_rmii_rtx")]
    ReducedMediaIndependentInterfaceRtx,
    /// Input 0, `gmac0_gtxclk`: `JH7110_SYSCLK_GMAC0_GTXCLK`, the SYS domain's gigabit transmit
    /// source clock, which is the multiplexer's reset value. `GigabitTransmit` alone names
    /// `GTXC`; the source variant names the `GIGABIT_TRANSMIT_SOURCE` clock.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[doc(alias = "gmac0_gtxclk")]
    GigabitTransmitSource,
}

impl TransmitParent {
    /// **The step that selects this parent** for `gmac0_tx`.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn step(self) -> Step<AlwaysOn> {
        Step::SelectParent {
            clock: ALWAYS_ON_CLOCK_GMAC0_TRANSMIT,
            parent: match self {
                Self::ReducedMediaIndependentInterfaceRtx => {
                    ALWAYS_ON_CLOCK_GMAC0_TRANSMIT_PARENT_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX
                }
                Self::GigabitTransmitSource => {
                    ALWAYS_ON_CLOCK_GMAC0_TRANSMIT_PARENT_GIGABIT_TRANSMIT
                }
            },
        }
    }
}

/// **One of the two inputs of `gmac1`'s transmit clock multiplexer**, the only values
/// [`Gmac1BringUp::with_transmit_parent`] takes.
///
/// It mirrors [`TransmitParent`] for the second Ethernet port: a compile-time type of two inputs,
/// so a caller cannot make a third. [`gmac1_transmit_parent`] reads one from a tree.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{Gmac1TransmitParent, Step, SYSTEM_CLOCK_GMAC1_TRANSMIT};
///
/// let step = Gmac1TransmitParent::ReducedMediaIndependentInterfaceRtx.step();
/// assert_eq!(
///     step,
///     Step::SelectParent { clock: SYSTEM_CLOCK_GMAC1_TRANSMIT, parent: 1 }
/// );
/// ```
///
/// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gmac1TransmitParent {
    /// Input 1, `gmac1_rmii_rtx`: `JH7110_SYSCLK_GMAC1_RMII_RTX` (clock 101), the reduced
    /// media-independent interface (RMII) reference clock. The upstream VisionFive 2 v1.3B tree
    /// assigns input 1 for `gmac1` as it does for `gmac0`.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    #[doc(alias = "gmac1_rmii_rtx")]
    ReducedMediaIndependentInterfaceRtx,
    /// Input 0, `gmac1_gtxclk`: `JH7110_SYSCLK_GMAC1_GTXCLK` (clock 100), the SYS domain's gigabit
    /// transmit source clock, which is the multiplexer's reset value.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    #[doc(alias = "gmac1_gtxclk")]
    GigabitTransmitSource,
}

impl Gmac1TransmitParent {
    /// **The step that selects this parent** for `gmac1_tx`.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{Gmac1TransmitParent, Step, SYSTEM_CLOCK_GMAC1_TRANSMIT};
    ///
    /// assert!(matches!(
    ///     Gmac1TransmitParent::GigabitTransmitSource.step(),
    ///     Step::SelectParent { clock, parent: 0 } if clock == SYSTEM_CLOCK_GMAC1_TRANSMIT
    /// ));
    /// ```
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    #[must_use]
    pub const fn step(self) -> Step<System> {
        Step::SelectParent {
            clock: SYSTEM_CLOCK_GMAC1_TRANSMIT,
            parent: match self {
                Self::ReducedMediaIndependentInterfaceRtx => 1,
                Self::GigabitTransmitSource => 0,
            },
        }
    }
}

/// **What `gmac1`, the second Ethernet controller, needs before its registers answer**: steps
/// wholly in the SYS domain, in the order [`Gmac1BringUp::steps`] gives.
///
/// The order mirrors [`Gmac0BringUp`]: the gigabit transmit gate (107) and precision-time-protocol
/// clock (102), then the transmit clock's parent when stated, then the bus clocks (98 and 97) and
/// the transmit clock (105), then the two resets (66 and 67). The parent is the board's, not the
/// chip's, so [`GMAC1_BRING_UP`] has no parent step until [`Gmac1BringUp::with_transmit_parent`]
/// is called. The fields are private, so the steps and their order are the crate's own.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{GMAC1_BRING_UP, Gmac1TransmitParent};
///
/// let plan = GMAC1_BRING_UP.with_transmit_parent(Gmac1TransmitParent::GigabitTransmitSource);
/// assert_eq!(plan.steps().count(), GMAC1_BRING_UP.steps().count() + 1);
/// ```
///
/// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Gmac1BringUp {
    /// `JH7110_SYSCLK_GMAC1_GTXC` (107).
    enable_gigabit_transmit: Step<System>,
    /// `JH7110_SYSCLK_GMAC1_PTP` (102).
    enable_precision_time_protocol: Step<System>,
    /// The transmit clock's parent, a [`Step::SelectParent`] of `JH7110_SYSCLK_GMAC1_TX`, or
    /// `None` to leave the multiplexer as it is.
    select_transmit_parent: Option<Step<System>>,
    /// `JH7110_SYSCLK_GMAC1_AXI` (98).
    enable_advanced_extensible_interface: Step<System>,
    /// `JH7110_SYSCLK_GMAC1_AHB` (97).
    enable_advanced_high_performance_bus: Step<System>,
    /// `JH7110_SYSCLK_GMAC1_TX` (105).
    enable_transmit: Step<System>,
    /// `JH7110_SYSRST_GMAC1_AXI` (66).
    release_advanced_extensible_interface: Step<System>,
    /// `JH7110_SYSRST_GMAC1_AHB` (67).
    release_advanced_high_performance_bus: Step<System>,
}

impl Gmac1BringUp {
    /// **This plan with the board's transmit parent**: `parent`'s step takes its place after the
    /// first two SYS clocks and before the next three, in place of any the plan held.
    /// [`gmac1_transmit_parent`] reads the parent from a tree.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{GMAC1_BRING_UP, Gmac1TransmitParent, Step};
    ///
    /// let parent = Gmac1TransmitParent::ReducedMediaIndependentInterfaceRtx;
    /// let plan = GMAC1_BRING_UP.with_transmit_parent(parent);
    /// assert_eq!(plan.steps().nth(2), Some(parent.step()));
    /// ```
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    #[must_use]
    pub const fn with_transmit_parent(mut self, parent: Gmac1TransmitParent) -> Self {
        self.select_transmit_parent = Some(parent.step());
        self
    }

    /// **The steps in the order to take them**: the two first SYS clocks, the transmit parent when
    /// the plan holds one, the three later SYS clocks and the two resets. A walker takes each in
    /// turn.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::GMAC1_BRING_UP;
    ///
    /// assert_eq!(GMAC1_BRING_UP.steps().count(), 7);
    /// ```
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    pub fn steps(&self) -> impl Iterator<Item = Step<System>> + use<> {
        [
            Some(self.enable_gigabit_transmit),
            Some(self.enable_precision_time_protocol),
            self.select_transmit_parent,
            Some(self.enable_advanced_extensible_interface),
            Some(self.enable_advanced_high_performance_bus),
            Some(self.enable_transmit),
            Some(self.release_advanced_extensible_interface),
            Some(self.release_advanced_high_performance_bus),
        ]
        .into_iter()
        .flatten()
    }

    /// The `index`th present step in the order [`Gmac1BringUp::steps`] yields them, counted without
    /// an iterator.
    pub(crate) fn step(&self, index: usize) -> Option<Step<System>> {
        let has_parent = self.select_transmit_parent.is_some();
        match index {
            0 => Some(self.enable_gigabit_transmit),
            1 => Some(self.enable_precision_time_protocol),
            2 if has_parent => self.select_transmit_parent,
            2 => Some(self.enable_advanced_extensible_interface),
            3 if has_parent => Some(self.enable_advanced_extensible_interface),
            3 => Some(self.enable_advanced_high_performance_bus),
            4 if has_parent => Some(self.enable_advanced_high_performance_bus),
            4 => Some(self.enable_transmit),
            5 if has_parent => Some(self.enable_transmit),
            5 => Some(self.release_advanced_extensible_interface),
            6 if has_parent => Some(self.release_advanced_extensible_interface),
            6 => Some(self.release_advanced_high_performance_bus),
            7 if has_parent => Some(self.release_advanced_high_performance_bus),
            _ => None,
        }
    }
}

/// **`gmac1`'s steps as the chip gives them**, with no transmit parent; see [`Gmac1BringUp`].
///
/// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
#[doc(alias = "gmac1")]
pub const GMAC1_BRING_UP: Gmac1BringUp = Gmac1BringUp {
    enable_gigabit_transmit: Step::EnableClock(SYSTEM_CLOCK_GMAC1_GIGABIT_TRANSMIT),
    enable_precision_time_protocol: Step::EnableClock(SYSTEM_CLOCK_GMAC1_PRECISION_TIME_PROTOCOL),
    select_transmit_parent: None,
    enable_advanced_extensible_interface: Step::EnableClock(
        SYSTEM_CLOCK_GMAC1_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
    enable_advanced_high_performance_bus: Step::EnableClock(
        SYSTEM_CLOCK_GMAC1_ADVANCED_HIGH_PERFORMANCE_BUS,
    ),
    enable_transmit: Step::EnableClock(SYSTEM_CLOCK_GMAC1_TRANSMIT),
    release_advanced_extensible_interface: Step::DeassertReset(
        SYSTEM_RESET_GMAC1_ADVANCED_EXTENSIBLE_INTERFACE,
    ),
    release_advanced_high_performance_bus: Step::DeassertReset(
        SYSTEM_RESET_GMAC1_ADVANCED_HIGH_PERFORMANCE_BUS,
    ),
};

/// Which provider a specifier in `assigned-clocks` or `assigned-clock-parents` names.
#[derive(Clone, Copy, PartialEq, Eq)]
enum AssignedClockProvider {
    AlwaysOn,
    System,
    Other,
}

/// One `<phandle id>` specifier, as its provider and its identifier.
#[derive(Clone, Copy)]
struct AssignedClock {
    provider: AssignedClockProvider,
    pointer_handle: u32,
    id: u32,
}

/// The phandle and the identifier of one eight-byte `<phandle id>` specifier, both big-endian.
fn split_specifier(specifier: &[u8; 8]) -> (u32, u32) {
    let [p0, p1, p2, p3, i0, i1, i2, i3] = *specifier;
    (
        u32::from_be_bytes([p0, p1, p2, p3]),
        u32::from_be_bytes([i0, i1, i2, i3]),
    )
}

/// The one-cell answer a provider's `#clock-cells` or `#reset-cells` must give.
const ONE_CELL: &[u8] = &[0, 0, 0, 1];

/// **Read one `<phandle id>` specifier of the property `property`**, an assigned-clocks list,
/// refusing a provider of other than one cell, which leaves the rest of the list unreadable.
fn assigned_clock<'t, E>(
    property: &'static str,
    specifier: &[u8; 8],
    provider: &mut impl FnMut(u32, &[u8]) -> Result<Option<&'t [u8]>, E>,
) -> Result<AssignedClock, Error<E>> {
    let (pointer_handle, id) = split_specifier(specifier);
    let mut lookup =
        |name: &[u8]| provider(pointer_handle, name).map_err(|source| Error::Lookup { source });
    if lookup(b"#clock-cells")? != Some(ONE_CELL) {
        return Err(Error::ProviderNotOneCell {
            property,
            pointer_handle,
        });
    }
    let names = |compatible: &[u8], want: &[u8]| compatible.split(|&b| b == 0).any(|c| c == want);
    let kind = match lookup(b"compatible")? {
        Some(c) if names(c, COMPATIBLE_ALWAYS_ON_CLOCK_AND_RESET_GENERATOR) => {
            AssignedClockProvider::AlwaysOn
        }
        Some(c) if names(c, COMPATIBLE_SYSTEM_CLOCK_AND_RESET_GENERATOR) => {
            AssignedClockProvider::System
        }
        _ => AssignedClockProvider::Other,
    };
    Ok(AssignedClock {
        provider: kind,
        pointer_handle,
        id,
    })
}

/// **`gmac0_tx`'s parent as the device tree assigns it, read from the tree and not the hardware.**
///
/// It reads a `gmac0` node's `assigned-clocks` and `assigned-clock-parents` with the same phandle
/// lookup [`DeviceSpecifiers`] takes, but more strictly: every provider must declare one cell.
///
/// The binding (\[assigned-clocks\]) pairs the two lists entry by entry. An entry whose clock is
/// the upstream tree's `aoncrg` clock `JH7110_AONCLK_GMAC0_TX` (5) gives the step, and its parent must be
/// one of the mux's two inputs: `aoncrg` clock `JH7110_AONCLK_GMAC0_RMII_RTX` (4) or `syscrg`
/// clock `JH7110_SYSCLK_GMAC0_GTXCLK` (108). Every other entry is another clock's business and is
/// passed over. A clocks list longer than the parents list is the binding's way of assigning
/// rates alone, so the extra clocks are not read. Either property `None`, or lists that assign
/// `gmac0_tx` no parent, give `Ok(None)`: no parent, and the mux keeps what is in it. `Ok(Some(parent))`
/// is one of the mux's two inputs, for [`Gmac0BringUp::with_transmit_parent`].
///
/// OpenBSD's drivers call `clock_set_assigned` from their attach functions, before they enable a
/// clock (`dwqe_fdt_attach`, \[openbsd-dwqe\]). It applies the same lists and passes over an entry
/// whose parent is a bare phandle `0`, leaving that clock's parent as it is
/// (\[openbsd-ofw-clock\]). This reader refuses that and any
/// provider of more than one cell rather than guess the stride; both published JH7110 trees use
/// one cell.
///
/// [assigned-clocks]: https://github.com/devicetree-org/dt-schema/blob/v2024.11/dtschema/schemas/clock/clock.yaml
///
/// # Errors
///
/// - [`Error::PartialSpecifier`] when either property is not a whole number of eight-byte
///   specifiers.
/// - [`Error::MoreParentsThanClocks`] when the parents outnumber the clocks.
/// - [`Error::ProviderNotOneCell`] when a specifier's provider does not have exactly one cell.
/// - [`Error::DuplicateTransmitClock`] when two entries assign `gmac0_tx`.
/// - [`Error::TransmitParentNotAnInput`] when the parent is neither of the mux's two inputs.
/// - [`Error::Lookup`] with the first error `provider` returns.
///
/// [`TransmitParent`] holds an example that reads a v1.3B tree.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "gmac0_tx")]
pub fn gmac0_transmit_parent<'t, E>(
    assigned_clocks: Option<&[u8]>,
    assigned_clock_parents: Option<&[u8]>,
    mut provider: impl FnMut(u32, &[u8]) -> Result<Option<&'t [u8]>, E>,
) -> Result<Option<TransmitParent>, Error<E>> {
    let (Some(clocks), Some(parents)) = (assigned_clocks, assigned_clock_parents) else {
        return Ok(None);
    };
    let clocks = whole_specifiers("assigned-clocks", clocks)?;
    let parents = whole_specifiers("assigned-clock-parents", parents)?;
    if parents.len() > clocks.len() {
        return Err(Error::MoreParentsThanClocks {
            clock_count: clocks.len(),
            parent_count: parents.len(),
        });
    }
    let mut found = None;
    for (clock, parent) in clocks.iter().zip(parents) {
        let clock = assigned_clock("assigned-clocks", clock, &mut provider)?;
        let parent = assigned_clock("assigned-clock-parents", parent, &mut provider)?;
        if (clock.provider, clock.id)
            != (
                AssignedClockProvider::AlwaysOn,
                ALWAYS_ON_CLOCK_GMAC0_TRANSMIT.index(),
            )
        {
            continue;
        }
        let input = match (parent.provider, parent.id) {
            (AssignedClockProvider::AlwaysOn, id)
                if id == ALWAYS_ON_CLOCK_GMAC0_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX.index() =>
            {
                TransmitParent::ReducedMediaIndependentInterfaceRtx
            }
            (AssignedClockProvider::System, id)
                if id == SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT_SOURCE.index() =>
            {
                TransmitParent::GigabitTransmitSource
            }
            _ => {
                return Err(Error::TransmitParentNotAnInput {
                    pointer_handle: parent.pointer_handle,
                    clock: parent.id,
                });
            }
        };
        if found.is_some() {
            return Err(Error::DuplicateTransmitClock);
        }
        found = Some(input);
    }
    Ok(found)
}

/// **`gmac1_tx`'s parent as the device tree assigns it, read from the tree and not the hardware.**
///
/// It reads a `gmac1` node's `assigned-clocks` and `assigned-clock-parents` with the same phandle
/// lookup [`DeviceSpecifiers`] takes, but more strictly: every provider must declare one cell.
/// The transmit clock is the upstream tree's `syscrg` clock `JH7110_SYSCLK_GMAC1_TX` (105); its
/// parent must be `syscrg` clock `JH7110_SYSCLK_GMAC1_RMII_RTX` (101) or
/// `JH7110_SYSCLK_GMAC1_GTXCLK` (100). Every other entry is passed over; a clocks list longer
/// than the parents list assigns rates alone. Either property `None`, or lists that assign
/// `gmac1_tx` no parent, give `Ok(None)`.
///
/// # Errors
///
/// - [`Error::PartialSpecifier`] when either property is not a whole number of eight-byte
///   specifiers.
/// - [`Error::MoreParentsThanClocks`] when the parents outnumber the clocks.
/// - [`Error::ProviderNotOneCell`] when a specifier's provider does not have exactly one cell.
/// - [`Error::DuplicateGmac1TransmitClock`] when two entries assign `gmac1_tx`.
/// - [`Error::Gmac1TransmitParentNotAnInput`] when the parent is neither of the mux's two inputs.
/// - [`Error::Lookup`] with the first error `provider` returns.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{Gmac1TransmitParent, Error, gmac1_transmit_parent};
///
/// let clocks = [0, 0, 0, 1, 0, 0, 0, 105];
/// let parents = [0, 0, 0, 1, 0, 0, 0, 101];
/// let provider = |_phandle: u32, name: &[u8]| -> Result<Option<&[u8]>, ()> {
///     Ok(match name {
///         b"compatible" => Some(b"starfive,jh7110-syscrg\0"),
///         _ => Some(&[0, 0, 0, 1]),
///     })
/// };
/// let parent = gmac1_transmit_parent(Some(&clocks), Some(&parents), provider)?;
/// assert_eq!(parent, Some(Gmac1TransmitParent::ReducedMediaIndependentInterfaceRtx));
/// # Ok::<(), Error<()>>(())
/// ```
///
/// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
#[doc(alias = "gmac1_tx")]
pub fn gmac1_transmit_parent<'t, E>(
    assigned_clocks: Option<&[u8]>,
    assigned_clock_parents: Option<&[u8]>,
    mut provider: impl FnMut(u32, &[u8]) -> Result<Option<&'t [u8]>, E>,
) -> Result<Option<Gmac1TransmitParent>, Error<E>> {
    let (Some(clocks), Some(parents)) = (assigned_clocks, assigned_clock_parents) else {
        return Ok(None);
    };
    let clocks = whole_specifiers("assigned-clocks", clocks)?;
    let parents = whole_specifiers("assigned-clock-parents", parents)?;
    if parents.len() > clocks.len() {
        return Err(Error::MoreParentsThanClocks {
            clock_count: clocks.len(),
            parent_count: parents.len(),
        });
    }
    let mut found = None;
    for (clock, parent) in clocks.iter().zip(parents) {
        let clock = assigned_clock("assigned-clocks", clock, &mut provider)?;
        let parent = assigned_clock("assigned-clock-parents", parent, &mut provider)?;
        if (clock.provider, clock.id)
            != (
                AssignedClockProvider::System,
                SYSTEM_CLOCK_GMAC1_TRANSMIT.index(),
            )
        {
            continue;
        }
        let input = match (parent.provider, parent.id) {
            (AssignedClockProvider::System, id)
                if id == SYSTEM_CLOCK_GMAC1_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX.index() =>
            {
                Gmac1TransmitParent::ReducedMediaIndependentInterfaceRtx
            }
            (AssignedClockProvider::System, id)
                if id == SYSTEM_CLOCK_GMAC1_GIGABIT_TRANSMIT_SOURCE.index() =>
            {
                Gmac1TransmitParent::GigabitTransmitSource
            }
            _ => {
                return Err(Error::Gmac1TransmitParentNotAnInput {
                    pointer_handle: parent.pointer_handle,
                    clock: parent.id,
                });
            }
        };
        if found.is_some() {
            return Err(Error::DuplicateGmac1TransmitClock);
        }
        found = Some(input);
    }
    Ok(found)
}

/// **A property's eight-byte `<phandle id>` specifiers**, refusing a property whose length is not
/// a whole number of them.
fn whole_specifiers<'b, E>(
    property: &'static str,
    bytes: &'b [u8],
) -> Result<&'b [[u8; 8]], Error<E>> {
    match bytes.as_chunks::<8>() {
        (specifiers, []) => Ok(specifiers),
        _ => Err(Error::PartialSpecifier {
            property,
            length_bytes: bytes.len(),
        }),
    }
}
