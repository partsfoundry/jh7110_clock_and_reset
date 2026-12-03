#![cfg_attr(not(test), no_std)]
//! The `StarFive` JH7110's clock and reset generator, as pure logic: register offsets, bit
//! positions, the bring-up plans, and what each of the chip's two device trees calls the
//! controllers.
//!
//! This never dereferences a pointer, so it is host-testable and Kani-reachable; the volatile
//! stores are the caller's. The word layout, the reset offsets and the phase-locked loop fields
//! come from the chip's reference manual ([trm-sys-crg], [trm-stg-crg], [trm-aon-crg], [trm-pll],
//! [trm-sys-syscon]). The clock and reset numbers and the controller nodes come from the upstream
//! device-tree bindings and sources, cited through the copies FreeBSD carries ([dts], [reset-ids],
//! [clock-ids]), and from the vendor U-Boot ([vendor-dts], [vendor-ids]), which agree. The BSD
//! drivers ([openbsd-stfclock], [freebsd-jh7110-clk], [netbsd-jh7110-clkc]) are the cross-checks.
//! One word per clock at `base + 4 * idx` with enable bit 31; a set reset-status bit means out of
//! reset ([`is_deasserted`]).

//! # The two device trees
//!
//! The crate reads no device tree. The caller finds a node and hands this crate its property
//! values. The upstream tree names one controller node per domain (`starfive,jh7110-stgcrg`, `-aoncrg`,
//! `-syscrg`); the vendor U-Boot names one clock node (`starfive,jh7110-clkgen`) and one reset node
//! (`starfive,jh7110-reset`), each carrying several windows told apart by `reg-names`. Each
//! [`RegisterWindow`] lists its spellings in the order to try them, and
//! [`RegisterWindow::locate`] picks the window out of a matched node's `reg`.
//! [`DeviceSpecifiers`] turns a node's `clocks` and `resets` into typed steps, one at a time,
//! asking the caller to look each phandle up. Each refusal is an [`Error`] that names its cause.
//!
//! The manual is the `StarFive` JH7110 Technical Reference Manual, Preliminary V2, 2023/4/24,
//! `JH7110-TRMEN-001`. FreeBSD links are pinned to `freebsd/freebsd-src` commit `f5f924ebd309`,
//! OpenBSD links to `openbsd/src` commit `67bfa48e18f3` and NetBSD links to `NetBSD/src` commit
//! `9a62250b4c30`; vendor links to `starfive-tech/u-boot` tag `VF2_v2.10.4`, commit `1ae835c25e3d`, the release a VisionFive 2
//! ships with. Every claim that names a revision was checked against these commits. The vendor branch `JH7110_VisionFive2_devel` was also read
//! at commit `c4c67bb66ae6`, and where the tag and the branch differ the item says which holds it.
//!
//! [trm-sys-crg]: https://doc-en.rvspace.org/JH7110/TRM/JH7110_TRM/sys_crg.html
//! [trm-stg-crg]: https://doc-en.rvspace.org/JH7110/TRM/JH7110_TRM/stg_crg.html
//! [trm-aon-crg]: https://doc-en.rvspace.org/JH7110/TRM/JH7110_TRM/aon_crg.html
//! [trm-pll]: https://doc-en.rvspace.org/JH7110/TRM/JH7110_TRM/system_pll.html
//! [trm-sys-syscon]: https://doc-en.rvspace.org/JH7110/TRM/JH7110_TRM/sys_syscon.html
//! [dts]: https://github.com/freebsd/freebsd-src/blob/f5f924ebd30937ca3935e2ed65c434a75f05b5ef/sys/contrib/device-tree/src/riscv/starfive/jh7110.dtsi
//! [reset-ids]: https://github.com/freebsd/freebsd-src/blob/f5f924ebd30937ca3935e2ed65c434a75f05b5ef/sys/contrib/device-tree/include/dt-bindings/reset/starfive,jh7110-crg.h
//! [clock-ids]: https://github.com/freebsd/freebsd-src/blob/f5f924ebd30937ca3935e2ed65c434a75f05b5ef/sys/contrib/device-tree/include/dt-bindings/clock/starfive,jh7110-crg.h
//! [openbsd-stfclock]: https://github.com/openbsd/src/blob/67bfa48e18f3f4f81c6fac4fde6b56b5a5ffc2c1/sys/arch/riscv64/dev/stfclock.c
//! [openbsd-stfrng]: https://github.com/openbsd/src/blob/67bfa48e18f3f4f81c6fac4fde6b56b5a5ffc2c1/sys/arch/riscv64/dev/stfrng.c
//! [openbsd-stfpcie]: https://github.com/openbsd/src/blob/67bfa48e18f3f4f81c6fac4fde6b56b5a5ffc2c1/sys/arch/riscv64/dev/stfpcie.c
//! [openbsd-dwqe]: https://github.com/openbsd/src/blob/67bfa48e18f3f4f81c6fac4fde6b56b5a5ffc2c1/sys/dev/fdt/if_dwqe_fdt.c
//! [openbsd-ofw-clock]: https://github.com/openbsd/src/blob/67bfa48e18f3f4f81c6fac4fde6b56b5a5ffc2c1/sys/dev/ofw/ofw_clock.c
//! [freebsd-jh7110-clk]: https://github.com/freebsd/freebsd-src/blob/f5f924ebd30937ca3935e2ed65c434a75f05b5ef/sys/dev/clk/starfive/jh7110_clk.c
//! [freebsd-jh7110-clk-aon]: https://github.com/freebsd/freebsd-src/blob/f5f924ebd30937ca3935e2ed65c434a75f05b5ef/sys/dev/clk/starfive/jh7110_clk_aon.c
//! [netbsd-jh7110-clkc]: https://github.com/NetBSD/src/blob/9a62250b4c30ec850d171e8ebbdd8e605c902e13/sys/arch/riscv/starfive/jh7110_clkc.c
//! [netbsd-jh71x0-clkc]: https://github.com/NetBSD/src/blob/9a62250b4c30ec850d171e8ebbdd8e605c902e13/sys/arch/riscv/starfive/jh71x0_clkc.h
//! [v1.3b-dts]: https://github.com/freebsd/freebsd-src/blob/f5f924ebd30937ca3935e2ed65c434a75f05b5ef/sys/contrib/device-tree/src/riscv/starfive/jh7110-starfive-visionfive-2-v1.3b.dts
//! [common-dts]: https://github.com/freebsd/freebsd-src/blob/f5f924ebd30937ca3935e2ed65c434a75f05b5ef/sys/contrib/device-tree/src/riscv/starfive/jh7110-common.dtsi
//! [vendor-dts]: https://github.com/starfive-tech/u-boot/blob/1ae835c25e3d8b7bc3c8981fb720f030c1892d57/arch/riscv/dts/jh7110.dtsi
//! [vendor-ids]: https://github.com/starfive-tech/u-boot/blob/1ae835c25e3d8b7bc3c8981fb720f030c1892d57/include/dt-bindings/clock/starfive-jh7110-clkgen.h

// Runs the README's usage example as a doctest, so a stranger's first copy of it compiles.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

mod error;

use core::marker::PhantomData;

pub use error::Error;

/// The bit that turns a clock on, in every one of this controller's per-clock words: `clk_icg`,
/// bit 31, "1: Clock enable" in every gated clock's table of the manual (\[trm-sys-crg\],
/// \[trm-stg-crg\], \[trm-aon-crg\]). NetBSD spells it `JH71X0_CLK_ENABLE` (\[netbsd-jh71x0-clkc\]).
pub const CLOCK_ENABLE: u32 = 1 << 31;

// ===== Domains as types =====
//
// A clock or reset number means nothing without its domain: clock 15 is the TRNG's bus clock in
// the STG domain and another clock entirely in SYS. Each domain is a type; `ClockId`, `ResetId`,
// `Step`, `Plan`, `Domain`, `RegisterWindow` and `WindowLocation` carry it, and the compiler
// refuses a mix.

/// **The SYS (system) domain, as a type.** It has no values: it only marks a [`ClockId`],
/// [`ResetId`], [`Step`], [`Plan`], [`Domain`], [`RegisterWindow`] or [`WindowLocation`] as
/// belonging to [`SYSTEM`].
#[doc(alias = "sys")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum System {}

/// **The STG (System-Top-Group) domain, as a type**, which marks what belongs to
/// [`SYSTEM_TOP_GROUP`].
#[doc(alias = "stg")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SystemTopGroup {}

/// **The always-on (`AON`) domain, as a type**, which marks what belongs to [`ALWAYS_ON`].
#[doc(alias = "aon")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AlwaysOn {}

/// **A clock of the domain `D`**, by its number in that domain's bindings (`JH7110_SYSCLK_*`,
/// `JH7110_STGCLK_*`, `JH7110_AONCLK_*` in \[clock-ids\]).
///
/// The domain is part of the type, so a clock of one domain cannot be handed to another
/// domain's [`Domain::clock_offset`], and a clock cannot stand where a reset belongs.
///
/// OpenBSD names a clock by its provider and an index, checked when the driver runs:
/// `clock_enable_cells` finds the provider by phandle and calls its `cd_enable` with the index
/// (\[openbsd-ofw-clock\]), and `stfclock` switches on the index inside each domain's own
/// function (\[openbsd-stfclock\]). Here the provider is a type parameter, so the pairing is
/// checked when the caller compiles.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{ClockId, SystemTopGroup, SYSTEM_TOP_GROUP};
///
/// let security_bus = ClockId::<SystemTopGroup>::new(15);
/// assert_eq!(SYSTEM_TOP_GROUP.clock_offset(security_bus), Some(0x3c));
/// ```
///
/// The same clock handed to the always-on domain does not compile:
///
/// ```compile_fail,E0308
/// use jh7110_clock_and_reset::{ClockId, SystemTopGroup, ALWAYS_ON};
///
/// let security_bus = ClockId::<SystemTopGroup>::new(15);
/// let _ = ALWAYS_ON.clock_offset(security_bus);
/// ```
pub struct ClockId<D> {
    index: u32,
    domain: PhantomData<fn() -> D>,
}

impl<D> ClockId<D> {
    /// The clock numbered `index` in `D`'s bindings. It is not checked here:
    /// [`Domain::clock_offset`] answers `None` for a number past the domain's clocks.
    #[must_use]
    pub const fn new(index: u32) -> Self {
        ClockId {
            index,
            domain: PhantomData,
        }
    }

    /// The clock's number in its domain.
    #[must_use]
    pub const fn index(self) -> u32 {
        self.index
    }
}

/// **A reset of the domain `D`**, by its number in that domain's bindings (`JH7110_SYSRST_*`,
/// `JH7110_STGRST_*`, `JH7110_AONRST_*` in \[reset-ids\]). Like [`ClockId`], its domain is part
/// of its type.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{ResetId, SystemTopGroup, SYSTEM_TOP_GROUP};
///
/// let security = ResetId::<SystemTopGroup>::new(3);
/// assert_eq!(SYSTEM_TOP_GROUP.reset_bit(security).map(|bit| bit.mask), Some(1 << 3));
/// ```
///
/// A clock where a reset belongs does not compile:
///
/// ```compile_fail,E0308
/// use jh7110_clock_and_reset::{ClockId, Step, SystemTopGroup};
///
/// let security_bus = ClockId::<SystemTopGroup>::new(15);
/// let _ = Step::DeassertReset(security_bus);
/// ```
pub struct ResetId<D> {
    index: u32,
    domain: PhantomData<fn() -> D>,
}

impl<D> ResetId<D> {
    /// The reset numbered `index` in `D`'s bindings. It is not checked here:
    /// [`Domain::reset_bit`] answers `None` for a number past the domain's resets.
    #[must_use]
    pub const fn new(index: u32) -> Self {
        ResetId {
            index,
            domain: PhantomData,
        }
    }

    /// The reset's number in its domain.
    #[must_use]
    pub const fn index(self) -> u32 {
        self.index
    }
}

/// A single step of a device's bring-up sequence in the domain `D`, in the order it must be taken.
///
/// Deliberately a plan rather than a pair of methods on a driver: the order is the load-bearing
/// part (OpenBSD's `stfrng_attach` enables both of the TRNG's clocks *before* it deasserts the
/// reset, \[openbsd-stfrng\], and `stfpcie_attach` every clock before every reset,
/// \[openbsd-stfpcie\]), and a plan is the only shape that lets a host test assert on the order
/// without a device. A driver walks the steps; it does not know which device it is bringing up.
#[non_exhaustive]
pub enum Step<D> {
    /// Set [`CLOCK_ENABLE`] in the domain's word for this clock.
    EnableClock(ClockId<D>),
    /// Clear this reset's bit in the domain's assert word, then wait for its status bit to read
    /// as [`is_deasserted`].
    DeassertReset(ResetId<D>),
    /// **Choose a multiplexed clock's parent**: replace the [`CLOCK_MULTIPLEXER_MASK`] field of this
    /// clock's word with `parent`, as FreeBSD's `jh7110_clk_set_mux` writes
    /// `idx << JH7110_MUX_SHIFT` under `JH7110_MUX_MASK` (\[freebsd-jh7110-clk\]). Taken before the same clock's
    /// `EnableClock`, so the switch happens while the clock is gated rather than glitching a
    /// running one.
    SelectParent {
        /// The multiplexed clock.
        clock: ClockId<D>,
        /// The parent's position in that clock's parent list.
        parent: u32,
    },
}

/// **A bring-up plan of the domain `D`**: its steps, in order, every one of them of `D`.
///
/// A plan of one domain cannot be taken for another's, since the domain is part of its type. A
/// device whose steps span two domains is not one plan: [`Gmac0BringUp`] names each of its steps.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{ClockId, Plan, ResetId, Step, SystemTopGroup, ENTROPY_BRING_UP};
///
/// let plan: Plan<'_, SystemTopGroup> = ENTROPY_BRING_UP;
/// assert_eq!(plan.steps()[2], Step::DeassertReset(ResetId::new(3)));
/// assert_eq!(plan.steps()[0], Step::EnableClock(ClockId::new(15)));
/// ```
///
/// The TRNG's plan, which is the STG domain's, is not an always-on plan:
///
/// ```compile_fail,E0308
/// use jh7110_clock_and_reset::{AlwaysOn, Plan, ENTROPY_BRING_UP};
///
/// let plan: Plan<'_, AlwaysOn> = ENTROPY_BRING_UP;
/// ```
pub struct Plan<'a, D> {
    steps: &'a [Step<D>],
}

impl<'a, D> Plan<'a, D> {
    /// A plan of these steps, walked in slice order.
    #[must_use]
    pub const fn new(steps: &'a [Step<D>]) -> Self {
        Plan { steps }
    }

    /// The steps, in the order to take them.
    #[must_use]
    pub const fn steps(&self) -> &'a [Step<D>] {
        self.steps
    }
}

// The marker types have no values, so these traits are written by hand rather than derived: a
// derive would ask the marker for them too, and a caller's own marker would need them.

/// Implements the value traits of an identifier, comparing its number alone.
macro_rules! identifier_traits {
    ($name:ident) => {
        impl<D> Clone for $name<D> {
            fn clone(&self) -> Self {
                *self
            }
        }
        impl<D> Copy for $name<D> {}
        impl<D> PartialEq for $name<D> {
            fn eq(&self, other: &Self) -> bool {
                self.index == other.index
            }
        }
        impl<D> Eq for $name<D> {}
        impl<D> PartialOrd for $name<D> {
            fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }
        impl<D> Ord for $name<D> {
            fn cmp(&self, other: &Self) -> core::cmp::Ordering {
                self.index.cmp(&other.index)
            }
        }
        impl<D> core::hash::Hash for $name<D> {
            fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
                self.index.hash(state);
            }
        }
        impl<D> core::fmt::Debug for $name<D> {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.debug_tuple(stringify!($name)).field(&self.index).finish()
            }
        }
    };
}

identifier_traits!(ClockId);
identifier_traits!(ResetId);

impl<D> Clone for Step<D> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D> Copy for Step<D> {}

impl<D> PartialEq for Step<D> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Step::EnableClock(a), Step::EnableClock(b)) => a == b,
            (Step::DeassertReset(a), Step::DeassertReset(b)) => a == b,
            (
                Step::SelectParent { clock, parent },
                Step::SelectParent {
                    clock: other_clock,
                    parent: other_parent,
                },
            ) => (clock, parent) == (other_clock, other_parent),
            _ => false,
        }
    }
}

impl<D> Eq for Step<D> {}

impl<D> core::hash::Hash for Step<D> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        core::mem::discriminant(self).hash(state);
        match self {
            Step::EnableClock(clock) => clock.hash(state),
            Step::DeassertReset(reset) => reset.hash(state),
            Step::SelectParent { clock, parent } => (clock, parent).hash(state),
        }
    }
}

impl<D> core::fmt::Debug for Step<D> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Step::EnableClock(clock) => f.debug_tuple("EnableClock").field(clock).finish(),
            Step::DeassertReset(reset) => f.debug_tuple("DeassertReset").field(reset).finish(),
            Step::SelectParent { clock, parent } => f
                .debug_struct("SelectParent")
                .field("clock", clock)
                .field("parent", parent)
                .finish(),
        }
    }
}

impl<D> Clone for Plan<'_, D> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D> Copy for Plan<'_, D> {}

impl<D> PartialEq for Plan<'_, D> {
    fn eq(&self, other: &Self) -> bool {
        self.steps == other.steps
    }
}

impl<D> Eq for Plan<'_, D> {}

impl<D> core::hash::Hash for Plan<'_, D> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.steps.hash(state);
    }
}

impl<D> core::fmt::Debug for Plan<'_, D> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("Plan").field(&self.steps).finish()
    }
}

/// **The clock multiplexer mask**: a multiplexed clock's parent field, bits 29:24 of its word,
/// which holds the parent's position in that clock's parent list. The manual gives every
/// multiplexed clock's `clk_mux_sel` as bits `[24:29]`, six bits, in the SYS and always-on tables
/// ([trm-sys-crg], [trm-aon-crg]). FreeBSD's `JH7110_MUX_MASK` is the same six bits
/// ([freebsd-jh7110-clk]). The BSD drivers disagree on the width: OpenBSD's `CLKMUX_MASK` masks
/// bits 25:24 ([openbsd-stfclock]) and NetBSD's `JH71X0_CLK_MUX_MASK` bits 27:24
/// ([netbsd-jh71x0-clkc]). The manual settles it at six.
///
/// [trm-sys-crg]: https://doc-en.rvspace.org/JH7110/TRM/JH7110_TRM/sys_crg.html
/// [trm-aon-crg]: https://doc-en.rvspace.org/JH7110/TRM/JH7110_TRM/aon_crg.html
/// [openbsd-stfclock]: https://github.com/openbsd/src/blob/67bfa48e18f3f4f81c6fac4fde6b56b5a5ffc2c1/sys/arch/riscv64/dev/stfclock.c
/// [freebsd-jh7110-clk]: https://github.com/freebsd/freebsd-src/blob/f5f924ebd30937ca3935e2ed65c434a75f05b5ef/sys/dev/clk/starfive/jh7110_clk.c
/// [netbsd-jh71x0-clkc]: https://github.com/NetBSD/src/blob/9a62250b4c30ec850d171e8ebbdd8e605c902e13/sys/arch/riscv/starfive/jh71x0_clkc.h
#[doc(
    alias = "clk_mux_sel",
    alias = "CLKMUX_MASK",
    alias = "JH7110_MUX_MASK",
    alias = "JH71X0_CLK_MUX_MASK"
)]
pub const CLOCK_MULTIPLEXER_MASK: u32 = 0x3f << CLOCK_MUX_SHIFT;

/// Where [`CLOCK_MULTIPLEXER_MASK`]'s field starts (`JH7110_MUX_SHIFT`).
pub(crate) const CLOCK_MUX_SHIFT: u32 = 24;

/// The divider field of a clock word, bits 23:0: the manual's `clk_divcfg` `[0:23]`
/// (\[trm-sys-crg\]), FreeBSD's `JH7110_DIV_MASK` (\[freebsd-jh7110-clk\]).
pub(crate) const CLOCK_DIVIDER_MASK: u32 = 0x00ff_ffff;

/// **One clock's word**, the 32 bits at `base + 4 * index` of its domain's window: the enable bit
/// 31 ([`CLOCK_ENABLE`]), the parent field bits 29:24 ([`CLOCK_MULTIPLEXER_MASK`]) of a
/// multiplexed clock, and the divider field bits 23:0 of a divided one (\[trm-sys-crg\]).
///
/// A type of its own rather than a bare `u32`, so a reset status word cannot be asked whether it is
/// enabled. Its setters refuse a value too wide for its field, where a mask would select another
/// parent or divider.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{ClockWord, Error};
///
/// let word = ClockWord::from_bits(2).with_enable(true).with_parent(1)?;
/// assert_eq!(word.to_bits(), 0x8100_0002);
/// assert!(word.is_enabled());
/// assert_eq!(word.divider(), 2);
/// assert!(matches!(
///     word.with_divider(1 << 24),
///     Err(Error::DividerTooWide { divider: 0x0100_0000, .. })
/// ));
/// # Ok::<(), Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ClockWord(u32);

impl ClockWord {
    /// The word as read from the register.
    #[must_use]
    pub const fn from_bits(bits: u32) -> Self {
        ClockWord(bits)
    }

    /// The word to write to the register.
    #[must_use]
    pub const fn to_bits(self) -> u32 {
        self.0
    }

    /// **Is this clock running?** True when [`CLOCK_ENABLE`] is set.
    #[must_use]
    pub const fn is_enabled(self) -> bool {
        self.0 & CLOCK_ENABLE != 0
    }

    /// The divider field, bits 23:0. A caller can print it beside the enable bit, so the card
    /// clock's source rate is read off the silicon rather than assumed from
    /// `assigned-clock-rates`.
    #[must_use]
    pub const fn divider(self) -> u32 {
        self.0 & CLOCK_DIVIDER_MASK
    }

    /// The word with [`CLOCK_ENABLE`] set or cleared, every other bit as found.
    #[must_use]
    pub const fn with_enable(self, enabled: bool) -> Self {
        if enabled {
            ClockWord(self.0 | CLOCK_ENABLE)
        } else {
            ClockWord(self.0 & !CLOCK_ENABLE)
        }
    }

    /// **The word with its parent replaced**, leaving the enable bit, the divider and every other
    /// field as they were.
    ///
    /// # Errors
    ///
    /// [`Error::ParentTooWide`] when `parent` does not fit the six-bit field.
    pub const fn with_parent(self, parent: u32) -> Result<Self, Error> {
        if parent > CLOCK_MULTIPLEXER_MASK >> CLOCK_MUX_SHIFT {
            return Err(Error::ParentTooWide { parent });
        }
        Ok(ClockWord(
            (self.0 & !CLOCK_MULTIPLEXER_MASK) | (parent << CLOCK_MUX_SHIFT),
        ))
    }

    /// **The word with its divider replaced**, every other bit (the enable, the parent) as found.
    ///
    /// # Errors
    ///
    /// [`Error::DividerTooWide`] when `divider` does not fit the 24-bit field.
    pub const fn with_divider(self, divider: u32) -> Result<Self, Error> {
        if divider > CLOCK_DIVIDER_MASK {
            return Err(Error::DividerTooWide { divider });
        }
        Ok(ClockWord((self.0 & !CLOCK_DIVIDER_MASK) | divider))
    }
}

/// **What the JH7110's TRNG needs before its registers answer**: the clocks and the reset the
/// upstream tree's `rng` node names (\[dts\]), in the order OpenBSD's `stfrng_attach` takes them
/// (\[openbsd-stfrng\]: `hclk`, then `ahb`, then the reset), cross-checked against
/// \[vendor-dts\]: clocks 15 and 16, then reset 3, all of the STG domain, so the plan is meaningless without [`SYSTEM_TOP_GROUP`].
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{
///     is_deasserted, ClockId, ResetId, Step, CLOCK_ENABLE, ENTROPY_BRING_UP, SYSTEM_TOP_GROUP,
/// };
///
/// // The TRNG's plan is two clocks then one reset, in that order, which is the order
/// // OpenBSD's `stfrng_attach` takes: both clocks run before the reset is released.
/// let (clock_15, clock_16, reset_3) = (ClockId::new(15), ClockId::new(16), ResetId::new(3));
/// assert_eq!(
///     ENTROPY_BRING_UP.steps(),
///     [Step::EnableClock(clock_15), Step::EnableClock(clock_16), Step::DeassertReset(reset_3)]
/// );
///
/// // Clock 15 lives one word per clock from the domain's base.
/// assert_eq!(SYSTEM_TOP_GROUP.clock_offset(clock_15), Some(0x3c));
/// assert_eq!(CLOCK_ENABLE, 1 << 31);
///
/// // Reset 3 is bit 3 of the word at 0x74, watched at 0x78. A SET status bit means
/// // "out of reset", which is the opposite of what the register name suggests.
/// let r = SYSTEM_TOP_GROUP.reset_bit(reset_3).unwrap();
/// assert_eq!((r.assert_offset, r.status_offset, r.mask), (0x74, 0x78, 1 << 3));
/// assert!(is_deasserted(0b1000, r.mask));
/// assert!(!is_deasserted(0b0111, r.mask));
/// ```
pub const ENTROPY_BRING_UP: Plan<'static, SystemTopGroup> = Plan::new(&[
    Step::EnableClock(STGCLK_SECURITY_AHB),
    Step::EnableClock(STGCLK_SECURITY_MISC_AHB),
    Step::DeassertReset(SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS),
]);

/// `JH7110_STGCLK_SEC_AHB` \[clock-ids\]; the vendor tree's `JH7110_SEC_HCLK` (205) rebased on
/// its stg group's start (190). The TRNG's `hclk`.
#[doc(alias = "JH7110_STGCLK_SEC_AHB")]
pub(crate) const STGCLK_SECURITY_AHB: ClockId<SystemTopGroup> = ClockId::new(15);

/// `JH7110_STGCLK_SEC_MISC_AHB` \[clock-ids\]; the vendor tree's `JH7110_SEC_MISCAHB_CLK` (206)
/// rebased the same way. The TRNG's second clock, `ahb` to the upstream tree and `miscahb_clk` to the
/// vendor, which is the same wire under two names.
#[doc(alias = "JH7110_STGCLK_SEC_MISC_AHB")]
pub(crate) const STGCLK_SECURITY_MISC_AHB: ClockId<SystemTopGroup> = ClockId::new(16);

/// `JH7110_STGRST_SEC_AHB` \[reset-ids\]; the vendor tree's `RSTN_U0_SEC_TOP_HRESETN` (131)
/// rebased on its stg group's start (128).
///
/// **It is a *shared* reset.** The manual names it `rstn_u0_sec_top_hresetn`, bit 3 of the STG
/// reset word (\[trm-stg-crg\]). By its name, it resets the whole security top block. The upstream tree
/// (\[dts\]) lists it in three nodes, the crypto engine at `0x1600_0000`, the `PL080` DMA at
/// `0x1600_8000` and the TRNG at `0x1600_c000`. Deasserting it is safe; asserting
/// it would reset a neighbor, which is why nothing in this crate offers an assert.
#[doc(alias = "JH7110_STGRST_SEC_AHB")]
pub const SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS: ResetId<SystemTopGroup> =
    ResetId::new(3);

/// **The always-on (`AON`) domain**, where `gmac0`'s bus clocks, its transmit clock mux and both
/// of its resets live.
///
/// Offsets from the manual's always-on reset tables (\[trm-aon-crg\]: the assert selector at
/// `0x38`, the status at `0x3c`), NetBSD's `JH7110_AONRST_ASSERT` and `JH7110_AONRST_STATUS`
/// (\[netbsd-jh7110-clkc\]); the counts from the bindings' `JH7110_AONRST_END` (8,
/// \[reset-ids\]) and `JH7110_AONCLK_END` (14, \[clock-ids\]). The chip's own abbreviation is `AON`, kept in the copied `AONCLK_*`
/// and `AONRST_*` names.
#[doc(alias = "aon")]
pub const ALWAYS_ON: Domain<AlwaysOn> = Domain::new(0x38, 0x3c, 8, 14);

/// **The always-on domain's register window**, `0x1700_0000`, size `0x1_0000`: the upstream tree's `aoncrg`
/// node and `reg-names` entry `"aon"`/`"aoncrg"` of both vendor nodes. The fallback when a tree
/// names none of them, for [`SYSTEM_TOP_GROUP_BASE_PHYSICAL_ADDRESS`]'s reason.
pub(crate) const ALWAYS_ON_BASE_PHYSICAL_ADDRESS: u64 = 0x1700_0000;

/// The always-on window's size, `0x10000` in every tree that names it.
pub(crate) const ALWAYS_ON_SIZE_BYTES: u64 = 0x1_0000;

/// **Always-on clock and reset generator (CRG)**, the device tree's `aoncrg` node (\[dts\]):
/// the upstream tree's dedicated always-on clock-and-reset controller node, `aoncrg: clock-controller@17000000`.
///
/// The vendor string is `starfive,jh7110-aoncrg`.
#[doc(alias = "clock and reset generator")]
pub const COMPATIBLE_ALWAYS_ON_CLOCK_AND_RESET_GENERATOR: &[u8] = b"starfive,jh7110-aoncrg";

/// The `reg-names` entry naming the always-on window in each vendor node's spelling (`"aon"` in
/// `clkgen`, the clock generator node, and `"aoncrg"` in `rstgen`, the reset generator node;
/// \[vendor-dts\]).
const VENDOR_CLOCK_GENERATOR_ALWAYS_ON_NAME: &[u8] = b"aon";
const VENDOR_RESET_GENERATOR_ALWAYS_ON_NAME: &[u8] = b"aoncrg";

/// `JH7110_AONCLK_GMAC0_AHB` \[clock-ids\]: a gate, `gmac0`'s `pclk`. Word `0x08`.
#[doc(alias = "JH7110_AONCLK_GMAC0_AHB")]
pub(crate) const ALWAYS_ON_CLOCK_GMAC0_ADVANCED_HIGH_PERFORMANCE_BUS: ClockId<AlwaysOn> =
    ClockId::new(2);
/// `JH7110_AONCLK_GMAC0_AXI`: a gate, `gmac0`'s `stmmaceth` (its control and status register (CSR) and bus clock). Word `0x0c`.
#[doc(alias = "JH7110_AONCLK_GMAC0_AXI")]
pub(crate) const ALWAYS_ON_CLOCK_GMAC0_ADVANCED_EXTENSIBLE_INTERFACE: ClockId<AlwaysOn> =
    ClockId::new(3);
/// **`gmac0` transmit clock** (`JH7110_AONCLK_GMAC0_TX` in \[clock-ids\]): a gate with a two-way mux, `gmac0_gtxclk` (0) or
/// `gmac0_rmii_rtx` (1). Word `0x14`, which the vendor U-Boot calls `GMAC5_0_CLK_TX_SHIFT`
/// and sets bit 24 of (`jh7110_gmac_sel_tx_to_rgmii` in \[vendor-board\]).
///
/// [vendor-board]: https://github.com/starfive-tech/u-boot/blob/1ae835c25e3d8b7bc3c8981fb720f030c1892d57/board/starfive/visionfive2/starfive_visionfive2.c
#[doc(alias = "JH7110_AONCLK_GMAC0_TX")]
#[doc(alias = "gmac0 transmit clock")]
pub(crate) const ALWAYS_ON_CLOCK_GMAC0_TRANSMIT: ClockId<AlwaysOn> = ClockId::new(5);
/// `JH7110_AONCLK_GMAC0_RMII_RTX` \[clock-ids\], **4**: `gmac0`'s reduced media-independent
/// interface (RMII) reference clock, the clock a tree's `assigned-clock-parents` names when it
/// feeds `gmac0_tx` from it. `RTX` is kept as written, since no source expands it.
#[doc(alias = "JH7110_AONCLK_GMAC0_RMII_RTX")]
pub(crate) const ALWAYS_ON_CLOCK_GMAC0_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX: ClockId<AlwaysOn> =
    ClockId::new(4);
/// `gmac0_tx`'s mux input 1, `gmac0_rmii_rtx`: the field value that selects
/// [`ALWAYS_ON_CLOCK_GMAC0_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX`], the same bit the
/// vendor U-Boot sets.
pub(crate) const ALWAYS_ON_CLOCK_GMAC0_TRANSMIT_PARENT_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX:
    u32 = 1;
/// `gmac0_tx`'s mux input 0, `gmac0_gtxclk`: the field value that selects
/// `SYSCLK_GMAC0_GTXCLK`, the SYS-domain gigabit transmit clock, which is the mux's reset value.
pub(crate) const ALWAYS_ON_CLOCK_GMAC0_TRANSMIT_PARENT_GIGABIT_TRANSMIT: u32 = 0;
/// `JH7110_AONRST_GMAC0_AXI` \[reset-ids\], `gmac0`'s `stmmaceth` reset. Bit 0 at `0x38`.
#[doc(alias = "JH7110_AONRST_GMAC0_AXI")]
pub(crate) const ALWAYS_ON_RESET_GMAC0_ADVANCED_EXTENSIBLE_INTERFACE: ResetId<AlwaysOn> =
    ResetId::new(0);
/// `JH7110_AONRST_GMAC0_AHB`, `gmac0`'s `ahb` reset. Bit 1 at `0x38`.
#[doc(alias = "JH7110_AONRST_GMAC0_AHB")]
pub(crate) const ALWAYS_ON_RESET_GMAC0_ADVANCED_HIGH_PERFORMANCE_BUS: ResetId<AlwaysOn> =
    ResetId::new(1);

/// `JH7110_SYSCLK_GMAC0_GTXCLK` \[clock-ids\]: a gated divider of PLL0 (phase-locked loop 0), the parent of
/// `gmac0_gtxc`. Word `0x1b0` of the SYS window.
pub(crate) const SYSCLK_GMAC0_GTXCLK: ClockId<System> = ClockId::new(108);
/// `JH7110_SYSCLK_GMAC0_PTP`: a gated divider, `gmac0`'s `ptp_ref`. Word `0x1b4`.
pub(crate) const SYSCLK_GMAC0_PTP: ClockId<System> = ClockId::new(109);
/// `JH7110_SYSCLK_GMAC0_GTXC`: a gate, `gmac0`'s `gtx`. Word `0x1bc`.
pub(crate) const SYSCLK_GMAC0_GTXC: ClockId<System> = ClockId::new(111);

/// **What `gmac0`, the first Ethernet controller, needs before its registers answer**: nine steps
/// over two domains, one named field each, declared in the order to take them.
///
/// It spans two domains, so it is not one [`Plan`]: each field's type names its domain, and a
/// walker hands each step to that domain's window in the order [`Gmac0BringUp::steps`] gives:
///
/// 1. The three SYS clocks, with the parent of `gtxc` first because enabling a gate under a gated
///    parent turns nothing on. They are every clock the upstream tree's `gmac0` node names that
///    lives in SYS.
/// 2. The transmit clock's parent, when a tree assigns one. The parent is the board's, not the
///    chip's, so [`GMAC0_BRING_UP`] holds `None`, and [`gmac0_transmit_parent`] reads a tree's
///    assignment. It comes before the always-on clocks, since a multiplexer is switched while its
///    gate is still off.
/// 3. The three always-on clocks, then both resets. Every clock before either reset is this
///    crate's own rule, the one every other plan here follows, and the order OpenBSD's
///    `stfrng_attach` and `stfpcie_attach` take. OpenBSD's `dwqe_fdt_attach` differs
///    (\[openbsd-dwqe\]): it enables `stmmaceth` and `pclk`, deasserts both resets, then enables
///    `tx` and `gtx`.
///
/// The struct is exhaustive on purpose: a step added to it is a breaking change, so a walker that
/// names every field learns of the new step when it compiles, rather than skip it.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{
///     Gmac0BringUp, GMAC0_BRING_UP, GMAC0_TRANSMIT_PARENT_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX,
/// };
///
/// let mut plan: Gmac0BringUp = GMAC0_BRING_UP; // A VisionFive 2 v1.3B's choice of parent:
/// plan.select_transmit_parent = Some(GMAC0_TRANSMIT_PARENT_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX);
/// ```
///
/// A SYS step does not fit an always-on field:
/// ```compile_fail,E0308
/// use jh7110_clock_and_reset::GMAC0_BRING_UP;
///
/// let mut plan = GMAC0_BRING_UP;
/// plan.enable_transmit = GMAC0_BRING_UP.enable_gigabit_transmit;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Gmac0BringUp {
    /// `JH7110_SYSCLK_GMAC0_GTXCLK` (108), the parent of `gtxc`.
    pub enable_gigabit_transmit_source: Step<System>,
    /// `JH7110_SYSCLK_GMAC0_GTXC` (111), the node's `gtx`.
    pub enable_gigabit_transmit: Step<System>,
    /// `JH7110_SYSCLK_GMAC0_PTP` (109), the node's `ptp_ref`.
    pub enable_precision_time_protocol: Step<System>,
    /// The transmit clock's parent, a [`Step::SelectParent`] of `JH7110_AONCLK_GMAC0_TX`, or
    /// `None` to leave the multiplexer as it is.
    pub select_transmit_parent: Option<Step<AlwaysOn>>,
    /// `JH7110_AONCLK_GMAC0_AXI` (3), the node's `stmmaceth`.
    pub enable_advanced_extensible_interface: Step<AlwaysOn>,
    /// `JH7110_AONCLK_GMAC0_AHB` (2), the node's `pclk`.
    pub enable_advanced_high_performance_bus: Step<AlwaysOn>,
    /// `JH7110_AONCLK_GMAC0_TX` (5), the node's `tx`.
    ///
    /// Its inverted twin (`gmac0_tx_inv`, index 6) and both receive clocks (7, 8) have no gate to
    /// enable: the manual gives their words (`0x18` to `0x20`) no `clk_icg` bit (\[trm-aon-crg\]),
    /// and FreeBSD registers `gmac0_tx_inv` as an inverter (\[freebsd-jh7110-clk-aon\]), so they
    /// are not steps.
    pub enable_transmit: Step<AlwaysOn>,
    /// `JH7110_AONRST_GMAC0_AXI` (0), the node's `stmmaceth` reset.
    pub release_advanced_extensible_interface: Step<AlwaysOn>,
    /// `JH7110_AONRST_GMAC0_AHB` (1), the node's `ahb` reset.
    pub release_advanced_high_performance_bus: Step<AlwaysOn>,
}

/// **One step of [`Gmac0BringUp`], tagged with its domain**, as [`Gmac0BringUp::steps`] yields
/// it. It has no wildcard, so a caller that names both arms learns of a third when it compiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gmac0Step {
    /// A step for the SYS window.
    System(Step<System>),
    /// A step for the always-on window.
    AlwaysOn(Step<AlwaysOn>),
}

impl Gmac0BringUp {
    /// **The nine steps in the order to take them**, each tagged with its domain: the three SYS
    /// clocks, the transmit parent (`None` when the plan holds none), the three always-on clocks
    /// and the two resets. This is the order the plan states; a walker takes each `Some` in turn
    /// and passes over a `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{GMAC0_BRING_UP, Gmac0Step};
    ///
    /// let steps = GMAC0_BRING_UP.steps();
    /// assert!(matches!(steps[0], Some(Gmac0Step::System(_))));
    /// assert_eq!(steps[3], None); // No transmit parent: the chip leaves it to the board.
    /// assert!(matches!(steps[8], Some(Gmac0Step::AlwaysOn(_))));
    /// ```
    #[must_use]
    pub const fn steps(&self) -> [Option<Gmac0Step>; 9] {
        let parent = match self.select_transmit_parent {
            Some(step) => Some(Gmac0Step::AlwaysOn(step)),
            None => None,
        };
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
    }
}

/// **`gmac0`'s steps as the chip gives them**, with no transmit parent; see [`Gmac0BringUp`].
#[doc(alias = "gmac0")]
pub const GMAC0_BRING_UP: Gmac0BringUp = Gmac0BringUp {
    enable_gigabit_transmit_source: Step::EnableClock(SYSCLK_GMAC0_GTXCLK),
    enable_gigabit_transmit: Step::EnableClock(SYSCLK_GMAC0_GTXC),
    enable_precision_time_protocol: Step::EnableClock(SYSCLK_GMAC0_PTP),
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

/// **`gmac0_tx` fed from `gmac0_rmii_rtx`**: the step that selects `gmac0_rmii_rtx`, the reduced
/// media-independent interface (RMII) clock that feeds both the transmit and the receive selectors
/// of Ethernet port 0, as `gmac0_tx`'s parent. No source expands `RTX`, so the name keeps it as
/// written.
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
/// [`gmac0_transmit_parent`] answers this step for that tree. It is the value for a caller that
/// has no tree to read, and a board whose electrically erasable programmable read-only memory (EEPROM) reports printed circuit board (PCB) revision `0xb2` is a v1.3B. The
/// v1.2A board file describes no `gmac0`, so it assigns no parent.
///
/// [v1.3b-dts]: https://github.com/freebsd/freebsd-src/blob/f5f924ebd30937ca3935e2ed65c434a75f05b5ef/sys/contrib/device-tree/src/riscv/starfive/jh7110-starfive-visionfive-2-v1.3b.dts
#[doc(alias = "rmii")]
#[doc(alias = "gmac0_rmii_rtx")]
pub const GMAC0_TRANSMIT_PARENT_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX: Step<AlwaysOn> =
    Step::SelectParent {
        clock: ALWAYS_ON_CLOCK_GMAC0_TRANSMIT,
        parent: ALWAYS_ON_CLOCK_GMAC0_TRANSMIT_PARENT_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX,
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
    phandle: u32,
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
    let (phandle, id) = split_specifier(specifier);
    let mut lookup =
        |name: &[u8]| provider(phandle, name).map_err(|source| Error::Lookup { source });
    if lookup(b"#clock-cells")? != Some(ONE_CELL) {
        return Err(Error::ProviderNotOneCell { property, phandle });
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
        phandle,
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
/// `gmac0_tx` no parent, give `Ok(None)`: no step, and the mux keeps what is in it. `Ok(Some(step))`
/// is always a [`Step::SelectParent`] of `gmac0_tx` with one of its two inputs, for
/// [`Gmac0BringUp::select_transmit_parent`].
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
/// - [`Error::TransmitClockAssignedTwice`] when two entries assign `gmac0_tx`.
/// - [`Error::TransmitParentNotAnInput`] when the parent is neither of the mux's two inputs.
/// - [`Error::Lookup`] with the first error `provider` returns.
#[doc(alias = "gmac0_tx")]
pub fn gmac0_transmit_parent<'t, E>(
    assigned_clocks: Option<&[u8]>,
    assigned_clock_parents: Option<&[u8]>,
    mut provider: impl FnMut(u32, &[u8]) -> Result<Option<&'t [u8]>, E>,
) -> Result<Option<Step<AlwaysOn>>, Error<E>> {
    let (Some(clocks), Some(parents)) = (assigned_clocks, assigned_clock_parents) else {
        return Ok(None);
    };
    let clocks = whole_specifiers("assigned-clocks", clocks)?;
    let parents = whole_specifiers("assigned-clock-parents", parents)?;
    if parents.len() > clocks.len() {
        return Err(Error::MoreParentsThanClocks {
            clocks: clocks.len(),
            parents: parents.len(),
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
                ALWAYS_ON_CLOCK_GMAC0_TRANSMIT_PARENT_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX
            }
            (AssignedClockProvider::System, id) if id == SYSCLK_GMAC0_GTXCLK.index() => {
                ALWAYS_ON_CLOCK_GMAC0_TRANSMIT_PARENT_GIGABIT_TRANSMIT
            }
            _ => {
                return Err(Error::TransmitParentNotAnInput {
                    phandle: parent.phandle,
                    id: parent.id,
                });
            }
        };
        if found.is_some() {
            return Err(Error::TransmitClockAssignedTwice);
        }
        found = Some(Step::SelectParent {
            clock: ALWAYS_ON_CLOCK_GMAC0_TRANSMIT,
            parent: input,
        });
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

/// Where one reset lives: which word to write, which word to watch, and which bit in both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ResetBit {
    /// Byte offset from the domain's base of the word whose bit is written to assert or deassert.
    pub assert_offset: u32,
    /// Byte offset from the domain's base of the word whose bit reports what the hardware did.
    pub status_offset: u32,
    /// The bit, in both words.
    pub mask: u32,
}

/// **Where one reset line is written and watched**, as physical addresses, and which bit of each
/// word it is. [`Domain::reset_bit_address`] answers it; [`ResetBit`] is the same line as offsets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ResetBitAddress {
    /// Physical address of the assert word, where clearing the bit releases the line.
    pub assert_address: u64,
    /// Physical address of the status word, where the bit reads as [`is_deasserted`] once it has.
    pub status_address: u64,
    /// The single bit of both words this line is.
    pub mask: u32,
}

/// The bytes of one register word.
const WORD_BYTES: u32 = 4;

/// One clock-and-reset domain of the JH7110: a register window, and where the resets sit in it.
///
/// The JH7110 has five ([vendor-dts]'s `reg-names = "syscrg", "stgcrg", "aoncrg", "ispcrg",
/// "voutcrg"`); [`SYSTEM_TOP_GROUP`], [`ALWAYS_ON`] and [`SYSTEM`] are described here, each only
/// as far as the devices this crate plans for need it. The arithmetic is general, so another domain is a
/// table entry rather than a rewrite: [`Domain::new`] describes it.
///
/// [vendor-dts]: https://github.com/starfive-tech/u-boot/blob/1ae835c25e3d8b7bc3c8981fb720f030c1892d57/arch/riscv/dts/jh7110.dtsi
pub struct Domain<D> {
    reset_assert: u32,
    reset_status: u32,
    resets: u32,
    clocks: u32,
    domain: PhantomData<fn() -> D>,
}

/// **The STG (System-Top-Group) domain**, which is where the TRNG's clocks and reset live. The
/// manual does not expand STG; the expansion is the name NetBSD's clock driver gives the domain
/// (\[netbsd-jh7110-clkc\]). The copied `STGCLK_*` and `STGRST_*` names keep the chip's
/// abbreviation.
///
/// Offsets from the manual's STG reset tables (\[trm-stg-crg\]: the assert selector at `0x74`,
/// the status at `0x78`), NetBSD's `JH7110_STGRST_ASSERT` and `JH7110_STGRST_STATUS`
/// (\[netbsd-jh7110-clkc\]); the counts
/// from the bindings' `JH7110_STGRST_END` (23, \[reset-ids\]) and `JH7110_STGCLK_END` (29,
/// \[clock-ids\]).
#[doc(alias = "stg")]
pub const SYSTEM_TOP_GROUP: Domain<SystemTopGroup> = Domain::new(0x74, 0x78, 23, 29);

/// **The STG domain's register window, as both published trees give it.**
///
/// The fallback [`SYSTEM_TOP_GROUP_WINDOW`] answers with when the tree names no controller, and
/// [`WindowLocation::from_tree`] says which happened. A firmware tree may omit or misdescribe the
/// controller, and two independently published trees agree on this number. A caller must not
/// store through a fallback on a machine that is not a JH7110: QEMU's riscv64 `virt` has nothing
/// mapped there.
pub(crate) const SYSTEM_TOP_GROUP_BASE_PHYSICAL_ADDRESS: u64 = 0x1023_0000;

/// The STG window's size, `0x10000` in both trees.
pub(crate) const SYSTEM_TOP_GROUP_SIZE_BYTES: u64 = 0x1_0000;

/// **The SYS domain**, which is where I2C5's clock and reset live, and so where the only road to
/// a VisionFive 2's PMIC starts.
///
/// Offsets from the manual's SYS reset tables (\[trm-sys-crg\]: four assert selectors from
/// `0x2f8`, four status words from `0x308`), NetBSD's `JH7110_SYSRST_ASSERT` and
/// `JH7110_SYSRST_STATUS` (\[netbsd-jh7110-clkc\]); the counts from the bindings' `JH7110_SYSRST_END` (126, \[reset-ids\])
/// and `JH7110_SYSCLK_END` (190, \[clock-ids\]). The vendor header of the U-Boot a VisionFive 2 ships with agrees on the clock
/// count, as `JH7110_CLK_SYS_REG_END 190`, which is the boundary between clocks that have a
/// register and the vendor's virtual ones numbered above it. The chip's own abbreviation is SYS,
/// kept in the copied `SYSCLK_*` and `SYSRST_*` names.
#[doc(alias = "sys")]
pub const SYSTEM: Domain<System> = Domain::new(0x2f8, 0x308, 126, 190);

/// **The SYS domain's register window**, `0x1302_0000`, size `0x1_0000`, in the upstream tree's `syscrg`
/// node and as `reg-names` entry `"sys"`/`"syscrg"` of both vendor nodes. The fallback when a tree
/// names none of them, for `SYSTEM_TOP_GROUP_BASE_PHYSICAL_ADDRESS`'s reason.
pub const SYSTEM_BASE_PHYSICAL_ADDRESS: u64 = 0x1302_0000;

/// The SYS window's size, `0x10000` in every tree that names it.
pub(crate) const SYSTEM_SIZE_BYTES: u64 = 0x1_0000;

/// `JH7110_SYSCLK_I2C5_APB` \[clock-ids\], and `JH7110_I2C5_CLK_APB` in the vendor header,
/// both **143**: the vendor numbers the SYS group first, so no rebase is needed. Word `0x23c`.
///
/// **This is I2C5's only gate.** The vendor U-Boot also names a `u5_dw_i2c_clk_core` (vendor id
/// 298) and prints it at `Starting kernel`. At `VF2_v2.10.4` the clock driver
/// (\[vendor-clk-driver\]) registers it as a gate on `osc` at `SYS_OFFSET(298)`, byte `0x4a8`,
/// past the last SYS word (id 190, `JH7110_CLK_SYS_REG_END`), so no register backs it. At the
/// vendor branch head (\[vendor-clk-driver-head\]) that driver registers no clock by this name.
/// The upstream tree's `DesignWare` node names this clock alone. So there is no second gate to turn on, and
/// 298 is not a word to write.
///
/// [vendor-clk-driver]: https://github.com/starfive-tech/u-boot/blob/1ae835c25e3d8b7bc3c8981fb720f030c1892d57/drivers/clk/starfive/clk-jh7110.c
/// [vendor-clk-driver-head]: https://github.com/starfive-tech/u-boot/blob/c4c67bb66ae6f41c98537d18cf5c3abc8b97b8e4/drivers/clk/starfive/clk-jh7110.c
pub(crate) const SYSCLK_I2C5_APB: ClockId<System> = ClockId::new(143);

/// `JH7110_SYSRST_I2C5_APB` \[reset-ids\], and `RSTN_U5_DW_I2C_APB` in the vendor header, both
/// **81**. Bit 17 of the word at `0x300`, watched at `0x310`.
///
/// **The reset a clock-only bring-up misses.** The vendor U-Boot removes its I2C driver before
/// handing over (`DM_FLAG_OS_PREPARE`), and `designware_i2c_remove` ends in `reset_release_bulk`
/// (\[vendor-i2c\]), whose `reset_release_all` *asserts* every reset before freeing it. The
/// OpenSBI of a VisionFive 2 re-enables a clock before its I2C transfer and never touches a reset.
/// A controller held in reset reads `IC_STATUS` as zero, so its transmit buffer empty poll can never
/// succeed. That stall is the likely reason a PMIC transfer fails after the hand-over; a board run
/// of the plan below is what would confirm it.
///
/// [vendor-i2c]: https://github.com/starfive-tech/u-boot/blob/1ae835c25e3d8b7bc3c8981fb720f030c1892d57/drivers/i2c/designware_i2c.c
pub(crate) const SYSRST_I2C5_APB: ResetId<System> = ResetId::new(81);

/// **What I2C5 needs before OpenSBI can reach the PMIC**, when the tree does not say. Clock first,
/// then reset, in [`ENTROPY_BRING_UP`]'s order, which is this crate's own rule.
pub const POWER_MANAGEMENT_CHIP_BUS_BRING_UP: Plan<'static, System> = Plan::new(&[
    Step::EnableClock(SYSCLK_I2C5_APB),
    Step::DeassertReset(SYSRST_I2C5_APB),
]);

/// **eMMC controller bus clock** (`JH7110_SYSCLK_SDIO0_AHB` in \[clock-ids\]), the vendor header's `JH7110_SDIO0_CLK_AHB`, both
/// **91**: the eMMC socket's controller's bus clock, `biu` in both trees. Word `0x16c`.
#[doc(alias = "JH7110_SYSCLK_SDIO0_AHB")]
#[doc(alias = "emmc controller bus clock")]
pub(crate) const SYSTEM_CLOCK_SD_IO_0_ADVANCED_HIGH_PERFORMANCE_BUS: ClockId<System> =
    ClockId::new(91);
/// **microSD controller bus clock** (`JH7110_SYSCLK_SDIO1_AHB`; vendor `JH7110_SDIO1_CLK_AHB`), both **92**: the microSD slot's
/// controller's bus clock. Word `0x170`.
#[doc(alias = "JH7110_SYSCLK_SDIO1_AHB")]
#[doc(alias = "microsd controller bus clock")]
pub(crate) const SYSTEM_CLOCK_SD_IO_1_ADVANCED_HIGH_PERFORMANCE_BUS: ClockId<System> =
    ClockId::new(92);
/// **eMMC controller card clock** (`JH7110_SYSCLK_SDIO0_SDCARD`; vendor `JH7110_SDIO0_CLK_SDCARD`), both **93**: the eMMC
/// controller's card clock source, `ciu`, a gated divider that the upstream tree (\[common-dts\]) and
/// the vendor branch head (\[vendor-board-dts-head\]) assign 50 megahertz (MHz); the board file at
/// `VF2_v2.10.4` (\[vendor-board-dts\]) assigns none. Word `0x174`.
///
/// [common-dts]: https://github.com/freebsd/freebsd-src/blob/f5f924ebd30937ca3935e2ed65c434a75f05b5ef/sys/contrib/device-tree/src/riscv/starfive/jh7110-common.dtsi
/// [vendor-board-dts]: https://github.com/starfive-tech/u-boot/blob/1ae835c25e3d8b7bc3c8981fb720f030c1892d57/arch/riscv/dts/starfive_visionfive2.dts
/// [vendor-board-dts-head]: https://github.com/starfive-tech/u-boot/blob/c4c67bb66ae6f41c98537d18cf5c3abc8b97b8e4/arch/riscv/dts/starfive_visionfive2.dts
#[doc(alias = "JH7110_SYSCLK_SDIO0_SDCARD")]
#[doc(alias = "emmc controller card clock")]
pub(crate) const SYSTEM_CLOCK_SD_IO_0_SD_CARD: ClockId<System> = ClockId::new(93);
/// **microSD controller card clock** (`JH7110_SYSCLK_SDIO1_SDCARD`; vendor `JH7110_SDIO1_CLK_SDCARD`), both **94**: the microSD
/// controller's `ciu`. Word `0x178`.
#[doc(alias = "JH7110_SYSCLK_SDIO1_SDCARD")]
#[doc(alias = "microsd controller card clock")]
pub(crate) const SYSTEM_CLOCK_SD_IO_1_SD_CARD: ClockId<System> = ClockId::new(94);
/// **eMMC controller reset** (`JH7110_SYSRST_SDIO0_AHB` in \[reset-ids\]): the eMMC controller's one reset. Bit 0 of the
/// word at `0x300`.
#[doc(alias = "JH7110_SYSRST_SDIO0_AHB")]
#[doc(alias = "emmc controller reset")]
pub(crate) const SYSTEM_RESET_SD_IO_0_ADVANCED_HIGH_PERFORMANCE_BUS: ResetId<System> =
    ResetId::new(64);
/// **microSD controller reset** (`JH7110_SYSRST_SDIO1_AHB`): the microSD controller's one reset. Bit 1 of the word at `0x300`.
#[doc(alias = "JH7110_SYSRST_SDIO1_AHB")]
#[doc(alias = "microsd controller reset")]
pub(crate) const SYSTEM_RESET_SD_IO_1_ADVANCED_HIGH_PERFORMANCE_BUS: ResetId<System> =
    ResetId::new(65);

/// **What each Secure Digital (SD) and MultiMediaCard (MMC) controller needs before its registers answer**, slot 0 (the eMMC socket) then
/// slot 1 (the microSD slot): both clocks the upstream tree's node names, then its reset, in
/// [`ENTROPY_BRING_UP`]'s order, which is this crate's own rule. OpenBSD's `dwmmc_attach` takes the same order
/// (`clock_enable_all`, then `reset_deassert_all`). Every step is idempotent, which matters here:
/// the vendor U-Boot has already brought the microSD controller up to load the boot script, and a
/// caller can read whether it left it that way before it walks the plan.
#[doc(alias = "sdio")]
pub const SD_IO_BRING_UP: [Plan<'static, System>; 2] = [
    Plan::new(&[
        Step::EnableClock(SYSTEM_CLOCK_SD_IO_0_ADVANCED_HIGH_PERFORMANCE_BUS),
        Step::EnableClock(SYSTEM_CLOCK_SD_IO_0_SD_CARD),
        Step::DeassertReset(SYSTEM_RESET_SD_IO_0_ADVANCED_HIGH_PERFORMANCE_BUS),
    ]),
    Plan::new(&[
        Step::EnableClock(SYSTEM_CLOCK_SD_IO_1_ADVANCED_HIGH_PERFORMANCE_BUS),
        Step::EnableClock(SYSTEM_CLOCK_SD_IO_1_SD_CARD),
        Step::DeassertReset(SYSTEM_RESET_SD_IO_1_ADVANCED_HIGH_PERFORMANCE_BUS),
    ]),
];

/// **The STG bus clock** (`JH7110_SYSCLK_NOC_BUS_STG_AXI` in \[clock-ids\]), **96**: the
/// network-on-chip port into the STG domain, the first clock the upstream tree's `pcie0` and `pcie1` nodes
/// name. Word `0x180`.
#[doc(alias = "JH7110_SYSCLK_NOC_BUS_STG_AXI")]
pub(crate) const SYSTEM_CLOCK_SYSTEM_TOP_GROUP_BUS: ClockId<System> = ClockId::new(96);
/// **The STG bus reset** (`JH7110_SYSRST_NOC_BUS_STG_AXI` in \[reset-ids\]), **30**: bit 30 of
/// the word at `0x2f8`. Releasing it is idempotent.
///
/// The manual names it `rstn_u0_sft7110_noc_bus_reset_stg_axi_n`, bit 30 of the first SYS reset
/// selector (\[trm-sys-crg\]). By its name, it resets the network-on-chip port into the STG domain. No node
/// of the upstream tree names it: its `pcie0` and `pcie1` nodes name the STG bus clock and not its
/// reset. Releasing it before the ports' STG steps is this crate's own rule, which follows the bus
/// the ports sit behind, not a source about the ports.
#[doc(alias = "JH7110_SYSRST_NOC_BUS_STG_AXI")]
#[doc(alias = "RSTN_U0_NOC_BUS_STG_AXI_N")]
pub(crate) const SYSTEM_RESET_SYSTEM_TOP_GROUP_BUS: ResetId<System> = ResetId::new(30);

/// **The Peripheral Component Interconnect (PCI) Express ports' STG clocks**
/// (\[clock-ids\]), indexed by port: the `TL` clock (`JH7110_STGCLK_PCIE0_TL` 10, `PCIE1_TL`
/// 13; the manual's `U0 Clock PCIe TL`, \[trm-stg-crg\], which does not expand `TL`), the bus
/// master clock (`JH7110_STGCLK_PCIE0_AXI_MST0` 8, `PCIE1_AXI_MST0` 11) and the register bus clock
/// (`JH7110_STGCLK_PCIE0_APB` 9, `PCIE1_APB` 12), in the order the upstream tree's nodes name them
/// (\[dts\]).
#[doc(alias = "JH7110_STGCLK_PCIE0_TL")]
#[doc(alias = "JH7110_STGCLK_PCIE1_TL")]
#[doc(alias = "JH7110_STGCLK_PCIE0_AXI_MST0")]
#[doc(alias = "JH7110_STGCLK_PCIE1_AXI_MST0")]
#[doc(alias = "JH7110_STGCLK_PCIE0_APB")]
#[doc(alias = "JH7110_STGCLK_PCIE1_APB")]
pub(crate) const SYSTEM_TOP_GROUP_CLOCKS_PCI_EXPRESS: [[ClockId<SystemTopGroup>; 3]; 2] = {
    let id = ClockId::new;
    [[id(10), id(8), id(9)], [id(13), id(11), id(12)]]
};

/// **The PCI Express ports' STG resets** (\[reset-ids\]), indexed by port, in the order
/// the upstream tree's nodes name them: `AXI_MST0`, `AXI_SLV0`, `AXI_SLV`, `BRG`, `CORE`, `APB`, which are
/// 11 to 16 for port 0 (`JH7110_STGRST_PCIE0_*`) and 17 to 22 for port 1.
#[doc(alias = "JH7110_STGRST_PCIE0_AXI_MST0")]
#[doc(alias = "JH7110_STGRST_PCIE1_AXI_MST0")]
#[doc(alias = "JH7110_STGRST_PCIE0_CORE")]
#[doc(alias = "JH7110_STGRST_PCIE1_CORE")]
pub(crate) const SYSTEM_TOP_GROUP_RESETS_PCI_EXPRESS: [[ResetId<SystemTopGroup>; 6]; 2] = {
    let id = ResetId::new;
    [
        [id(11), id(12), id(13), id(14), id(15), id(16)],
        [id(17), id(18), id(19), id(20), id(21), id(22)],
    ]
};

/// **What either PCI Express port needs from the SYS domain**: the STG bus clock, then the STG bus
/// reset. Walk it before [`PCI_EXPRESS_SYSTEM_TOP_GROUP_BRING_UP`], whose words sit behind that
/// bus. Firmware that has already used the STG domain (for the TRNG, say) has left both on, and
/// both steps are idempotent.
#[doc(alias = "pcie")]
pub const PCI_EXPRESS_SYSTEM_BRING_UP: Plan<'static, System> = Plan::new(&[
    Step::EnableClock(SYSTEM_CLOCK_SYSTEM_TOP_GROUP_BUS),
    Step::DeassertReset(SYSTEM_RESET_SYSTEM_TOP_GROUP_BUS),
]);

/// **What each PCI Express port needs from the STG domain**, port 0 then port 1: the three clocks
/// its upstream node names, then its six resets, in OpenBSD's order (`stfpcie_attach` calls
/// `clock_enable_all`, then `reset_deassert_all`, \[openbsd-stfpcie\]). The port's physical (PHY) layer and
/// glue words answer only after this.
#[doc(alias = "pcie")]
#[doc(alias = "stg")]
pub const PCI_EXPRESS_SYSTEM_TOP_GROUP_BRING_UP: [Plan<'static, SystemTopGroup>; 2] = [
    Plan::new(&PCI_EXPRESS_PORT_0_STEPS),
    Plan::new(&PCI_EXPRESS_PORT_1_STEPS),
];

/// Port 0's STG steps, a named constant so that a plan can borrow it for good.
const PCI_EXPRESS_PORT_0_STEPS: [Step<SystemTopGroup>; 9] = port_steps(0);
/// Port 1's STG steps.
const PCI_EXPRESS_PORT_1_STEPS: [Step<SystemTopGroup>; 9] = port_steps(1);

/// Port `port`'s STG steps, built from the two tables so a plan cannot name the other port's ids.
const fn port_steps(port: usize) -> [Step<SystemTopGroup>; 9] {
    let clocks = SYSTEM_TOP_GROUP_CLOCKS_PCI_EXPRESS[port];
    let resets = SYSTEM_TOP_GROUP_RESETS_PCI_EXPRESS[port];
    [
        Step::EnableClock(clocks[0]),
        Step::EnableClock(clocks[1]),
        Step::EnableClock(clocks[2]),
        Step::DeassertReset(resets[0]),
        Step::DeassertReset(resets[1]),
        Step::DeassertReset(resets[2]),
        Step::DeassertReset(resets[3]),
        Step::DeassertReset(resets[4]),
        Step::DeassertReset(resets[5]),
    ]
}

// ===== The rate chain of the SYS domain =====
//
// The rate of a clock is its parent's rate over its own divider, back to the 24 MHz oscillator or a
// phase-locked loop. The functions below follow the chain from `bus_root` to I2C5's input clock
// and to the SD/MMC card clocks. Everything here is host-testable arithmetic over words the
// caller reads; the sources are the vendor trees cited in the crate's header.

/// The SYS **syscon** window, `0x1303_0000`: where the phase-locked loop (PLL) control words live, distinct from
/// [`SYSTEM_BASE_PHYSICAL_ADDRESS`]'s CRG window the clock words live in. Vendor `jh7110-regs.h` at `VF2_v2.10.4`
/// (\[vendor-regs\]: `SYS_SYSCON_BASE 0x13030000`, `SYS_CRG_BASE 0x13020000`), which resolves
/// what looked like an overlap between the PLL words at `0x2c..0x34` and the early clock words:
/// different windows, same offsets. SYS is the chip's abbreviation for [`SYSTEM`], and syscon is
/// its system-controller block.
///
/// [vendor-regs]: https://github.com/starfive-tech/u-boot/blob/1ae835c25e3d8b7bc3c8981fb720f030c1892d57/arch/riscv/include/asm/arch-jh7110/jh7110-regs.h
#[doc(alias = "system syscon")]
#[doc(alias = "syscon")]
#[doc(alias = "SYS_SYSCON_BASE")]
pub const SYSTEM_CONTROLLER_BASE_PHYSICAL_ADDRESS: u64 = 0x1303_0000;

/// The SYS syscon window's size, matching the CRG window's. The name follows
/// [`SYSTEM_CONTROLLER_BASE_PHYSICAL_ADDRESS`]'s.
pub const SYSTEM_CONTROLLER_SIZE_BYTES: u64 = 0x1_0000;

/// `JH7110_BUS_ROOT` in the vendor header, **5**. Word `0x14`: a mux
/// whose bit 24 picks `osc` (0) or `pll2_out` (1), per the vendor clock driver's registration
/// (`bus_root_sels`, `starfive_clk_mux(..., SYS_OFFSET(JH7110_BUS_ROOT), 1, ...)`).
#[doc(alias = "JH7110_SYSCLK_BUS_ROOT")]
pub const SYSTEM_CLOCK_BUS_ROOT: ClockId<System> = ClockId::new(5);

/// `JH7110_AXI_CFG0`, **7**. Word `0x1c`: a one-based 2-bit divider off `bus_root`.
#[doc(alias = "JH7110_SYSCLK_AXI_CFG0")]
pub const SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0: ClockId<System> =
    ClockId::new(7);

/// `JH7110_STG_AXIAHB`, **8**. Word `0x20`: a one-based 2-bit divider off `axi_cfg0`.
#[doc(alias = "JH7110_SYSCLK_STG_AXIAHB")]
pub const SYSTEM_CLOCK_SYSTEM_TOP_GROUP_ADVANCED_EXTENSIBLE_INTERFACE_ADVANCED_HIGH_PERFORMANCE_BUS: ClockId<System> = ClockId::new(8);

/// `JH7110_APB_BUS_FUNC`, **11**. Word `0x2c`: a one-based 4-bit divider off `stg_axiahb`, the
/// last divider before the advanced peripheral bus (APB) tree that `u5_dw_i2c_clk_apb` (gate id 143, bit 31 only) sits on.
#[doc(alias = "JH7110_SYSCLK_APB_BUS_FUNC")]
pub const SYSTEM_CLOCK_ADVANCED_PERIPHERAL_BUS_FUNCTION: ClockId<System> = ClockId::new(11);

/// The oscillator every JH7110 rate chain is rooted in, 24 MHz, `refclk` in the vendor PLL code.
pub(crate) const OSCILLATOR_HERTZ: u64 = 24_000_000;

/// The vendor PLL code's default for a PLL it cannot interpret (`deffreq` for `PLL2`), returned
/// rather than guessed from fields that are not in integer mode.
pub(crate) const PHASE_LOCKED_LOOP_2_DEFAULT_HERTZ: u64 = 1_188_000_000;

/// **The words the I2C input-clock chain reads**, one struct so the caller can read them in one
/// place and the arithmetic can be tested without a device. The CRG
/// words come from [`SYSTEM`]'s window at the offsets the ids above give; the PLL2 words from
/// [`SYSTEM_CONTROLLER_BASE_PHYSICAL_ADDRESS`]'s window at `0x2c` (`DACPD` bit 15, `DSMPD` bit 16, `FBDIV` bits 28:17), `0x30`
/// (`POSTDIV1` bits 29:28) and `0x34` (`PREDIV` bits 5:0), exactly the vendor `pll.c` masks.
#[doc(alias = "i2c")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InterIntegratedCircuitClockWords {
    /// Word `0x14` of the CRG: `bus_root`'s mux, bit 24.
    pub bus_root: u32,
    /// Word `0x1c`: `axi_cfg0`'s divider, bits 1:0, one-based.
    pub advanced_extensible_interface_configuration_0: u32,
    /// Word `0x20`: `stg_axiahb`'s divider, bits 1:0, one-based.
    pub system_top_group_advanced_extensible_interface_advanced_high_performance_bus: u32,
    /// Word `0x2c` of the CRG: `apb_bus_func`'s divider, bits 3:0, one-based.
    pub advanced_peripheral_bus_function: u32,
    /// SYS syscon word `0x2c`: PLL2's `DACPD`, `DSMPD` and `FBDIV`.
    pub phase_locked_loop_2_dacpd_dsmpd_and_feedback_divider_word: u32,
    /// SYS syscon word `0x30`: PLL2's `POSTDIV1`, bits 29:28.
    pub phase_locked_loop_2_post_divider_1_word: u32,
    /// SYS syscon word `0x34`: PLL2's `PREDIV`, bits 5:0.
    pub phase_locked_loop_2_pre_divider_word: u32,
}

/// A one-based divider field of `width` bits: the value when nonzero, 1 when the field reads zero
/// (a zero a one-based divider never means, and a boot that left one is a fact the caller's print
/// should carry rather than a divide-by-zero).
#[must_use]
pub const fn one_based_divider(word: u32, width: u32) -> u64 {
    let mask = if width >= 32 {
        u32::MAX
    } else {
        (1 << width) - 1
    };
    let value = (word & mask) as u64;
    if value == 0 { 1 } else { value }
}

/// **The I2C input clock of the PMIC's bus**, the frequency the `DesignWare` I2C databook calls
/// `ic_clk`, from the words above: the rate chain
/// `bus_root -> axi_cfg0 -> stg_axiahb -> apb_bus_func -> (gate) u5_dw_i2c_clk_apb`. Every step is
/// the vendor clock driver's own registration; the gates do not divide. PLL2's rate follows the
/// vendor `pll.c` exactly: integer mode (`dacpd == 1 && dsmpd == 1`) is
/// `24 MHz * feedback_divider / (pre_divider * post_divider_1)` (the vendor code's `fbdiv`, `prediv` and
/// `postdiv1`). Fractional mode (`dacpd == 0 && dsmpd == 0`) adds the 24-bit fraction, as the
/// manual's "Fraction Multiple Mode" gives it, `Fvco = Fref * (NI + NF) / M` with
/// `NF = frac / 2^24` (\[trm-pll\]; `frac` is bits 23:0 of syscon word `0x30`,
/// \[trm-sys-syscon\]):
/// `(24 MHz * fraction / 2^24 + 24 MHz * feedback_divider) / (pre_divider * post_divider_1)`. The mixed
/// modes, and a zero feedback divider, give the vendor's own default rather than a
/// guess. The u64 divisions truncate, as the vendor's do. OpenBSD's
/// `stfclock_get_frequency_jh7110_pll` (\[openbsd-stfclock\]) is the cross-check: the same
/// formula, but it scales the fraction to thousandths before it divides, so its last digits can
/// differ, and it returns 0 where this returns the vendor default.
#[must_use]
#[doc(alias = "ic_clk")]
#[doc(alias = "i2c")]
pub const fn inter_integrated_circuit_5_clock_hertz(
    words: &InterIntegratedCircuitClockWords,
) -> u64 {
    advanced_extensible_interface_configuration_0_hertz(words)
        / one_based_divider(
            words.system_top_group_advanced_extensible_interface_advanced_high_performance_bus,
            2,
        )
        / one_based_divider(words.advanced_peripheral_bus_function, 4)
}

/// **`axi_cfg0`'s rate**: `bus_root` (PLL2 or the oscillator, by its mux) over `axi_cfg0`'s own
/// divider. The parent of both the PMIC bus's clock chain ([`inter_integrated_circuit_5_clock_hertz`]) and the SD/MMC
/// controllers' card clocks ([`SYSTEM_CLOCK_SD_IO_SD_CARD`]), each a registration in the vendor clock driver.
///
#[must_use]
#[doc(alias = "axi_cfg0")]
pub const fn advanced_extensible_interface_configuration_0_hertz(
    words: &InterIntegratedCircuitClockWords,
) -> u64 {
    let parent = if (words.bus_root >> 24) & 1 == 1 {
        let dacpd = (words.phase_locked_loop_2_dacpd_dsmpd_and_feedback_divider_word >> 15) & 1;
        let dsmpd = (words.phase_locked_loop_2_dacpd_dsmpd_and_feedback_divider_word >> 16) & 1;
        let feedback_divider = ((words.phase_locked_loop_2_dacpd_dsmpd_and_feedback_divider_word
            >> 17)
            & 0xfff) as u64;
        let pre_divider_raw = (words.phase_locked_loop_2_pre_divider_word & 0x3f) as u64;
        let pre_divider = if pre_divider_raw == 0 {
            1
        } else {
            pre_divider_raw
        };
        let post_divider_1 = 1u64 << ((words.phase_locked_loop_2_post_divider_1_word >> 28) & 3);
        let fraction = (words.phase_locked_loop_2_post_divider_1_word & 0x00ff_ffff) as u64;
        if dacpd == 1 && dsmpd == 1 && feedback_divider > 0 {
            OSCILLATOR_HERTZ * feedback_divider / (pre_divider * post_divider_1)
        } else if dacpd == 0 && dsmpd == 0 && feedback_divider > 0 {
            // Fractional mode: the fraction is bits 23:0 of the post-divider word, a 24-bit binary
            // fraction of the feedback divider.
            (OSCILLATOR_HERTZ * fraction / (1 << 24) + OSCILLATOR_HERTZ * feedback_divider)
                / (pre_divider * post_divider_1)
        } else {
            PHASE_LOCKED_LOOP_2_DEFAULT_HERTZ
        }
    } else {
        OSCILLATOR_HERTZ
    };
    parent / one_based_divider(words.advanced_extensible_interface_configuration_0, 2)
}

/// **Each SD/MMC controller's card clock** (`ciu` in the tree), by controller index: the eMMC
/// socket's, then the microSD slot's. Each divides [`advanced_extensible_interface_configuration_0_hertz`] by its own one-based divider.
#[doc(alias = "JH7110_SYSCLK_SDIO0_SDCARD")]
#[doc(alias = "JH7110_SYSCLK_SDIO1_SDCARD")]
pub const SYSTEM_CLOCK_SD_IO_SD_CARD: [ClockId<System>; 2] =
    [SYSTEM_CLOCK_SD_IO_0_SD_CARD, SYSTEM_CLOCK_SD_IO_1_SD_CARD];

/// The card clocks' largest divider (the vendor driver registers them with a maximum of 15).
pub const MAXIMUM_SD_CARD_DIVIDER: u32 = 15;

/// **The divider that brings a card clock to at most `want_hertz`** from `parent_hertz`: the smallest
/// that does, so the rate is as close below the ask as the divider allows, clamped to
/// `1..=`[`MAXIMUM_SD_CARD_DIVIDER`]. The tree's `assigned-clock-rates` is a rate the OS is asked to
/// program, and the firmware of a VisionFive 2 leaves this divider at 2, four times the tree's 50 MHz.
#[must_use]
pub const fn sd_card_divider_for(parent_hertz: u64, want_hertz: u64) -> u32 {
    if want_hertz == 0 {
        return MAXIMUM_SD_CARD_DIVIDER;
    }
    let divider = parent_hertz.div_ceil(want_hertz);
    if divider < 1 {
        1
    } else if divider > MAXIMUM_SD_CARD_DIVIDER as u64 {
        MAXIMUM_SD_CARD_DIVIDER
    } else {
        divider as u32
    }
}

impl<D> Clone for Domain<D> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D> Copy for Domain<D> {}

impl<D> PartialEq for Domain<D> {
    fn eq(&self, other: &Self) -> bool {
        (
            self.reset_assert,
            self.reset_status,
            self.resets,
            self.clocks,
        ) == (
            other.reset_assert,
            other.reset_status,
            other.resets,
            other.clocks,
        )
    }
}

impl<D> Eq for Domain<D> {}

impl<D> core::fmt::Debug for Domain<D> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Domain")
            .field("reset_assert", &self.reset_assert)
            .field("reset_status", &self.reset_status)
            .field("resets", &self.resets)
            .field("clocks", &self.clocks)
            .finish()
    }
}

impl<D> Domain<D> {
    /// **A domain**, from the byte offsets of its first reset-assert word and its first
    /// reset-status word, and how many resets and clocks it has. `D` is the type that marks its
    /// identifiers and plans; a caller describing a domain this crate does not declares a type of
    /// its own for it.
    #[must_use]
    pub const fn new(reset_assert: u32, reset_status: u32, resets: u32, clocks: u32) -> Self {
        Domain {
            reset_assert,
            reset_status,
            resets,
            clocks,
            domain: PhantomData,
        }
    }

    /// Byte offset from the base of the first reset-assert word.
    #[must_use]
    pub const fn reset_assert(&self) -> u32 {
        self.reset_assert
    }

    /// Byte offset from the base of the first reset-status word.
    #[must_use]
    pub const fn reset_status(&self) -> u32 {
        self.reset_status
    }

    /// How many resets this domain has. Bounds [`Domain::reset_bit`], so an out-of-range id
    /// cannot become a write to whatever word the arithmetic lands on.
    #[must_use]
    pub const fn resets(&self) -> u32 {
        self.resets
    }

    /// How many clocks this domain has, bounding [`Domain::clock_offset`] for the same reason.
    #[must_use]
    pub const fn clocks(&self) -> u32 {
        self.clocks
    }

    /// The byte offset of `clock`'s word, or `None` if this domain has no such clock.
    ///
    /// One 32-bit word per clock, in index order: the manual's tables step by four from the
    /// window's base, clock index times four (\[trm-sys-crg\]: `0x14` is clock 5, `0x23c` clock
    /// 143). A clock of another domain does not compile here, and the `Option` refuses a number
    /// past this domain's clocks rather than answer an offset into another register.
    #[must_use]
    pub const fn clock_offset(&self, clock: ClockId<D>) -> Option<u32> {
        if clock.index >= self.clocks {
            return None;
        }
        clock.index.checked_mul(WORD_BYTES)
    }

    /// Where `reset` is written and watched, or `None` if this domain has no such reset.
    ///
    /// 32 resets to a word: the manual's SYS selectors are four consecutive words, bit
    /// `index % 32` of word `index / 32` (\[trm-sys-crg\]), and FreeBSD's `jh7110_reset_assert` and NetBSD's
    /// `jh7110_clkc_reset_set` compute the same (\[freebsd-jh7110-clk\],
    /// \[netbsd-jh7110-clkc\]). The
    /// STG domain has 23, so every one of them is in word zero; the arithmetic is written out
    /// anyway because the SYS domain has 126 and would otherwise be a second implementation of
    /// the same rule.
    #[must_use]
    pub const fn reset_bit(&self, reset: ResetId<D>) -> Option<ResetBit> {
        let id = reset.index;
        if id >= self.resets {
            return None;
        }
        let word = (id / 32) * WORD_BYTES;
        let (Some(assert_offset), Some(status_offset)) = (
            self.reset_assert.checked_add(word),
            self.reset_status.checked_add(word),
        ) else {
            return None;
        };
        Some(ResetBit {
            assert_offset,
            status_offset,
            mask: 1 << (id % 32),
        })
    }

    /// **The physical address of `clock`'s word** in this domain's window at `location`: the
    /// window's base plus [`Domain::clock_offset`].
    ///
    /// `None` when this domain has no such clock, when the word does not lie whole inside
    /// `location`'s size, when the word would run past the last 64-bit address, or when the
    /// address is not a multiple of four. The last three come from a tree whose `reg` is wrong or a
    /// caller's own [`Domain::new`] whose offsets or counts are.
    ///
    /// A location of another domain does not compile. FreeBSD's `jh7110_clk_set_gate` adds the
    /// offset to the base its controller's own device mapped (\[freebsd-jh7110-clk\]), so there the
    /// pairing is whichever device the clock was registered with; here it is a type parameter.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{ClockId, SYSTEM_TOP_GROUP, SYSTEM_TOP_GROUP_WINDOW};
    ///
    /// let location = SYSTEM_TOP_GROUP_WINDOW.fallback();
    /// let address = SYSTEM_TOP_GROUP.clock_address(&location, ClockId::new(15));
    /// assert_eq!(address, Some(0x1023_003c));
    /// ```
    ///
    /// The always-on domain's window does not stand in for the STG domain's:
    ///
    /// ```compile_fail,E0308
    /// use jh7110_clock_and_reset::{ClockId, ALWAYS_ON_WINDOW, SYSTEM_TOP_GROUP};
    ///
    /// let location = ALWAYS_ON_WINDOW.fallback();
    /// let _ = SYSTEM_TOP_GROUP.clock_address(&location, ClockId::new(15));
    /// ```
    #[must_use]
    pub const fn clock_address(
        &self,
        location: &WindowLocation<D>,
        clock: ClockId<D>,
    ) -> Option<u64> {
        match self.clock_offset(clock) {
            Some(offset) => location.word_address(offset),
            None => None,
        }
    }

    /// **The physical addresses `reset` is written and watched at** in this domain's window at
    /// `location`, with its mask: the window's base plus each offset of [`Domain::reset_bit`].
    ///
    /// `None` when this domain has no such reset, and when either word is one
    /// [`Domain::clock_address`] would refuse.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{ResetId, SYSTEM_TOP_GROUP, SYSTEM_TOP_GROUP_WINDOW};
    ///
    /// let location = SYSTEM_TOP_GROUP_WINDOW.fallback();
    /// let reset = SYSTEM_TOP_GROUP
    ///     .reset_bit_address(&location, ResetId::new(3))
    ///     .expect("the STG domain has 23 resets");
    /// assert_eq!(reset.assert_address, 0x1023_0074);
    /// assert_eq!(reset.status_address, 0x1023_0078);
    /// assert_eq!(reset.mask, 1 << 3);
    /// ```
    ///
    /// The SYS domain's window does not stand in for the STG domain's:
    ///
    /// ```compile_fail,E0308
    /// use jh7110_clock_and_reset::{ResetId, SYSTEM_TOP_GROUP, SYSTEM_WINDOW};
    ///
    /// let location = SYSTEM_WINDOW.fallback();
    /// let _ = SYSTEM_TOP_GROUP.reset_bit_address(&location, ResetId::new(3));
    /// ```
    #[must_use]
    pub const fn reset_bit_address(
        &self,
        location: &WindowLocation<D>,
        reset: ResetId<D>,
    ) -> Option<ResetBitAddress> {
        let Some(bit) = self.reset_bit(reset) else {
            return None;
        };
        let (Some(assert_address), Some(status_address)) = (
            location.word_address(bit.assert_offset),
            location.word_address(bit.status_offset),
        ) else {
            return None;
        };
        Some(ResetBitAddress {
            assert_address,
            status_address,
            mask: bit.mask,
        })
    }
}

/// **Is this reset released?** Given a status word and a reset's mask.
///
/// The sense is inverted from what the name `status` suggests and the inversion is not this
/// crate's invention. FreeBSD's `jh7110_reset_is_asserted` reports a line asserted when its status
/// bit is clear (\[freebsd-jh7110-clk\]), and NetBSD's `jh7110_clkc_reset_set` polls until
/// `asserted = (status & bit) == 0` matches what it wrote (\[netbsd-jh7110-clkc\]). So a **set**
/// bit is a line that is out of reset. The manual's status tables repeat the assert tables'
/// "1: Assert reset" wording (\[trm-sys-crg\]), which does not settle the sense. Getting this
/// backwards would produce a driver that waits forever on a device that came up correctly, which
/// is the failure this function exists to have exactly one copy of.
#[must_use]
pub const fn is_deasserted(status_word: u32, mask: u32) -> bool {
    status_word & mask != 0
}

/// **Where the domain `D`'s registers are**, as [`RegisterWindow::locate`] read from a tree or as
/// [`RegisterWindow::fallback`] gives it. Only a window of `D` makes one, and nothing changes it
/// after, so [`Domain::clock_address`] and [`Domain::reset_bit_address`] add an offset to a base of
/// the same domain.
///
/// # Examples
///
/// The always-on window's location is not an STG location:
///
/// ```compile_fail,E0308
/// use jh7110_clock_and_reset::{SystemTopGroup, WindowLocation, ALWAYS_ON_WINDOW};
///
/// let location: WindowLocation<SystemTopGroup> = ALWAYS_ON_WINDOW.fallback();
/// ```
pub struct WindowLocation<D> {
    base_physical_address: u64,
    size_bytes: u64,
    from_tree: bool,
    compatible: Option<&'static [u8]>,
    domain: PhantomData<fn() -> D>,
}

impl<D> WindowLocation<D> {
    /// Physical base of the register window.
    #[must_use]
    pub const fn base_physical_address(&self) -> u64 {
        self.base_physical_address
    }

    /// Its size in bytes.
    #[must_use]
    pub const fn size_bytes(&self) -> u64 {
        self.size_bytes
    }

    /// **True when the device tree said so, false when this is the window's constant.** The one
    /// answer a caller's log must carry: a base that came from a constant is a base nobody on
    /// that machine confirmed, and a reader three months later cannot re-derive which it was.
    #[must_use]
    pub const fn from_tree(&self) -> bool {
        self.from_tree
    }

    /// Which `compatible` string matched, or `None` when nothing did and the constant was used.
    #[must_use]
    pub const fn compatible(&self) -> Option<&'static [u8]> {
        self.compatible
    }

    /// The physical address of the register word at `offset`, or `None` when the word does not
    /// lie whole inside the window, runs past the last address, or is not word-aligned.
    const fn word_address(&self, offset: u32) -> Option<u64> {
        // Neither sum can overflow: `offset` is a `u32`, widened first.
        let offset = offset as u64;
        if offset + WORD_BYTES as u64 > self.size_bytes {
            return None;
        }
        let Some(address) = self.base_physical_address.checked_add(offset) else {
            return None;
        };
        // An aligned word also ends at or before the last address.
        if !address.is_multiple_of(WORD_BYTES as u64) {
            return None;
        }
        Some(address)
    }
}

impl<D> Clone for WindowLocation<D> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D> Copy for WindowLocation<D> {}

impl<D> PartialEq for WindowLocation<D> {
    fn eq(&self, other: &Self) -> bool {
        (
            self.base_physical_address,
            self.size_bytes,
            self.from_tree,
            self.compatible,
        ) == (
            other.base_physical_address,
            other.size_bytes,
            other.from_tree,
            other.compatible,
        )
    }
}

impl<D> Eq for WindowLocation<D> {}

impl<D> core::fmt::Debug for WindowLocation<D> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("WindowLocation")
            .field("base_physical_address", &self.base_physical_address)
            .field("size_bytes", &self.size_bytes)
            .field("from_tree", &self.from_tree)
            .field("compatible", &self.compatible)
            .finish()
    }
}

/// **STG clock and reset generator (CRG)**, the device tree's `stgcrg` node (\[dts\]):
/// the upstream tree's dedicated STG clock-and-reset controller node.
///
/// The vendor string is `starfive,jh7110-stgcrg`.
#[doc(alias = "clock and reset generator")]
pub const COMPATIBLE_SYSTEM_TOP_GROUP_CLOCK_AND_RESET_GENERATOR: &[u8] = b"starfive,jh7110-stgcrg";

/// **Vendor clock generator** (the `clkgen` node, \[vendor-dts\]): the vendor U-Boot's single
/// clock controller covering sys, stg and aon. This is the one the firmware of a VisionFive 2 actually
/// serves, if it serves either.
#[doc(alias = "clock generator")]
pub const COMPATIBLE_VENDOR_CLOCK_GENERATOR: &[u8] = b"starfive,jh7110-clkgen";

/// **Vendor reset generator** (the `rstgen` node, \[vendor-dts\]): the vendor U-Boot's separate
/// reset controller, whose `reg` list covers the same windows. Tried last: it names the same
/// address as the clkgen node, so it is only reached by a tree that carries one and not the other.
#[doc(alias = "reset generator")]
pub const COMPATIBLE_VENDOR_RESET_GENERATOR: &[u8] = b"starfive,jh7110-reset";

/// The `reg-names` entry naming the STG window, in each vendor node's own spelling
/// (`"stg"` in `clkgen`, `"stgcrg"` in `rstgen`; \[vendor-dts\]).
const VENDOR_CLOCK_GENERATOR_SYSTEM_TOP_GROUP_NAME: &[u8] = b"stg";
const VENDOR_RESET_GENERATOR_SYSTEM_TOP_GROUP_NAME: &[u8] = b"stgcrg";

/// **SYS clock and reset generator (CRG)**, the device tree's `syscrg` node (\[dts\]):
/// the upstream tree's dedicated SYS clock-and-reset controller node, `syscrg: clock-controller@13020000`.
///
/// The vendor string is `starfive,jh7110-syscrg`.
#[doc(alias = "clock and reset generator")]
pub const COMPATIBLE_SYSTEM_CLOCK_AND_RESET_GENERATOR: &[u8] = b"starfive,jh7110-syscrg";

/// The `reg-names` entry naming the SYS window, in each vendor node's own spelling (`"sys"` in
/// `clkgen`, `"syscrg"` in `rstgen`; \[vendor-dts\]). Window 0 in both today, found by name anyway
/// for the reason [`RegisterWindow`] gives.
const VENDOR_CLOCK_GENERATOR_SYSTEM_NAME: &[u8] = b"sys";
const VENDOR_RESET_GENERATOR_SYSTEM_NAME: &[u8] = b"syscrg";

/// One way a device tree names a domain's window: a node's `compatible`, and the `reg-names`
/// entry that selects the window when the node carries several.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct WindowSpelling {
    /// The node's `compatible` string.
    pub compatible: &'static [u8],
    /// The `reg-names` entry naming the window, or `None` for a node whose single `reg` is it.
    pub window: Option<&'static [u8]>,
}

/// How many `reg` entries a matched node may carry. Five, because the vendor `rstgen` node names
/// five windows and a short buffer would silently truncate the list `reg-names` is indexing into.
pub const MAXIMUM_REGISTER_ENTRIES: usize = 5;

/// **Where the domain `D`'s registers are, in every spelling the two trees use.**
///
/// A caller tries [`RegisterWindow::spellings`] in order, the upstream tree's first, and asks
/// [`RegisterWindow::locate`] about the first node that matches; a tree that names none of them gets
/// [`RegisterWindow::fallback`], the constant both published trees agree on, with
/// [`WindowLocation::from_tree`] false. The two vendor nodes carry several windows and are indexed
/// by `reg-names`, not position. An answer is not evidence that the machine is a JH7110.
///
/// OpenBSD's `stfclock_attach` maps its node's one `reg` and picks the domain's functions by
/// comparing the node's `compatible` when the driver runs (\[openbsd-stfclock\]). Here the domain
/// is part of the window's type, and its locations keep it.
pub struct RegisterWindow<D> {
    spellings: &'static [WindowSpelling],
    base_physical_address: u64,
    size_bytes: u64,
    domain: PhantomData<fn() -> D>,
}

impl<D> Clone for RegisterWindow<D> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D> Copy for RegisterWindow<D> {}

impl<D> PartialEq for RegisterWindow<D> {
    fn eq(&self, other: &Self) -> bool {
        (self.spellings, self.base_physical_address, self.size_bytes)
            == (
                other.spellings,
                other.base_physical_address,
                other.size_bytes,
            )
    }
}

impl<D> Eq for RegisterWindow<D> {}

impl<D> core::fmt::Debug for RegisterWindow<D> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("RegisterWindow")
            .field("spellings", &self.spellings)
            .field("base_physical_address", &self.base_physical_address)
            .field("size_bytes", &self.size_bytes)
            .finish()
    }
}

impl<D> RegisterWindow<D> {
    /// The spellings to try, in order.
    #[must_use]
    pub const fn spellings(&self) -> &'static [WindowSpelling] {
        self.spellings
    }

    /// The window's base in both published trees.
    #[must_use]
    pub const fn base_physical_address(&self) -> u64 {
        self.base_physical_address
    }

    /// The window's size in both published trees.
    #[must_use]
    pub const fn size_bytes(&self) -> u64 {
        self.size_bytes
    }

    /// The answer for a tree that names none of [`RegisterWindow::spellings`].
    #[must_use]
    pub const fn fallback(&self) -> WindowLocation<D> {
        WindowLocation {
            base_physical_address: self.base_physical_address,
            size_bytes: self.size_bytes,
            from_tree: false,
            compatible: None,
            domain: PhantomData,
        }
    }

    /// **Where this window is**, by one of its own `spelling`s, from the matched node's `reg`
    /// entries and, for a spelling with a [`WindowSpelling::window`], its `reg-names`.
    ///
    /// # Errors
    ///
    /// Picking a window by position because one tree happened to put it there is a fact nobody
    /// wrote down, so each of these is refused, and [`RegisterWindow::fallback`] is the honest
    /// answer instead:
    ///
    /// - [`Error::SpellingOfAnotherWindow`] when `spelling` is not one of
    ///   [`RegisterWindow::spellings`], so another domain's spelling cannot make a location of `D`.
    /// - [`Error::NoRegisterEntries`] when the node has no `reg` entry.
    /// - [`Error::RegisterNamesAbsent`] when a multi-window spelling's node has no `reg-names`.
    /// - [`Error::RegisterNameNotFound`] when its `reg-names` lacks the entry.
    /// - [`Error::RegisterNamePastEntries`] when its `reg-names` names one past the end of `reg`.
    ///
    /// The entries and names are the caller's word: nothing here can tell that they came from the
    /// node the spelling matched.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{Error, PhysicalRegion, ALWAYS_ON_WINDOW, SYSTEM_TOP_GROUP_WINDOW};
    ///
    /// let region = PhysicalRegion { base_physical_address: 0x1023_0000, size_bytes: 0x1_0000 };
    /// let spelling = &SYSTEM_TOP_GROUP_WINDOW.spellings()[0];
    /// let location = SYSTEM_TOP_GROUP_WINDOW.locate(spelling, &[region], None)?;
    /// assert!(location.from_tree());
    /// assert_eq!(
    ///     ALWAYS_ON_WINDOW.locate(spelling, &[region], None),
    ///     Err(Error::SpellingOfAnotherWindow)
    /// );
    /// # Ok::<(), Error>(())
    /// ```
    pub fn locate(
        &self,
        spelling: &WindowSpelling,
        regions: &[PhysicalRegion],
        register_names: Option<&[u8]>,
    ) -> Result<WindowLocation<D>, Error> {
        if !self.spellings.contains(spelling) {
            return Err(Error::SpellingOfAnotherWindow);
        }
        if regions.is_empty() {
            return Err(Error::NoRegisterEntries);
        }
        let index = match spelling.window {
            None => 0,
            Some(want) => {
                let names = register_names.ok_or(Error::RegisterNamesAbsent)?;
                let index = name_index(names, want).ok_or(Error::RegisterNameNotFound)?;
                if index >= regions.len() {
                    return Err(Error::RegisterNamePastEntries {
                        index,
                        entries: regions.len(),
                    });
                }
                index
            }
        };
        let region = regions[index];
        Ok(WindowLocation {
            base_physical_address: region.base_physical_address,
            size_bytes: region.size_bytes,
            from_tree: true,
            compatible: Some(spelling.compatible),
            domain: PhantomData,
        })
    }
}

/// **The STG window**, where the TRNG's clocks and reset live.
#[doc(alias = "stg", alias = "STG_WINDOW")]
pub const SYSTEM_TOP_GROUP_WINDOW: RegisterWindow<SystemTopGroup> = RegisterWindow {
    spellings: &[
        WindowSpelling {
            compatible: COMPATIBLE_SYSTEM_TOP_GROUP_CLOCK_AND_RESET_GENERATOR,
            window: None,
        },
        WindowSpelling {
            compatible: COMPATIBLE_VENDOR_CLOCK_GENERATOR,
            window: Some(VENDOR_CLOCK_GENERATOR_SYSTEM_TOP_GROUP_NAME),
        },
        WindowSpelling {
            compatible: COMPATIBLE_VENDOR_RESET_GENERATOR,
            window: Some(VENDOR_RESET_GENERATOR_SYSTEM_TOP_GROUP_NAME),
        },
    ],
    base_physical_address: SYSTEM_TOP_GROUP_BASE_PHYSICAL_ADDRESS,
    size_bytes: SYSTEM_TOP_GROUP_SIZE_BYTES,
    domain: PhantomData,
};

/// **The always-on window**, where `gmac0`'s bus clocks, transmit clock and resets live.
#[doc(alias = "aon", alias = "AON_WINDOW")]
pub const ALWAYS_ON_WINDOW: RegisterWindow<AlwaysOn> = RegisterWindow {
    spellings: &[
        WindowSpelling {
            compatible: COMPATIBLE_ALWAYS_ON_CLOCK_AND_RESET_GENERATOR,
            window: None,
        },
        WindowSpelling {
            compatible: COMPATIBLE_VENDOR_CLOCK_GENERATOR,
            window: Some(VENDOR_CLOCK_GENERATOR_ALWAYS_ON_NAME),
        },
        WindowSpelling {
            compatible: COMPATIBLE_VENDOR_RESET_GENERATOR,
            window: Some(VENDOR_RESET_GENERATOR_ALWAYS_ON_NAME),
        },
    ],
    base_physical_address: ALWAYS_ON_BASE_PHYSICAL_ADDRESS,
    size_bytes: ALWAYS_ON_SIZE_BYTES,
    domain: PhantomData,
};

/// **The SYS window**, where I2C5's clock and reset live.
#[doc(alias = "sys", alias = "SYS_WINDOW")]
pub const SYSTEM_WINDOW: RegisterWindow<System> = RegisterWindow {
    spellings: &[
        WindowSpelling {
            compatible: COMPATIBLE_SYSTEM_CLOCK_AND_RESET_GENERATOR,
            window: None,
        },
        WindowSpelling {
            compatible: COMPATIBLE_VENDOR_CLOCK_GENERATOR,
            window: Some(VENDOR_CLOCK_GENERATOR_SYSTEM_NAME),
        },
        WindowSpelling {
            compatible: COMPATIBLE_VENDOR_RESET_GENERATOR,
            window: Some(VENDOR_RESET_GENERATOR_SYSTEM_NAME),
        },
    ],
    base_physical_address: SYSTEM_BASE_PHYSICAL_ADDRESS,
    size_bytes: SYSTEM_SIZE_BYTES,
    domain: PhantomData,
};

/// **One entry of a node's `reg`**: where a register window starts and how long it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PhysicalRegion {
    /// Physical base of the window.
    pub base_physical_address: u64,
    /// Its size in bytes.
    pub size_bytes: u64,
}

/// The position of `want` in a device-tree string list (null (NUL) separated, NUL terminated).
///
/// The one trailing NUL is the last entry's terminator and is not a separator: `"sys\0stg\0aon\0"`
/// has three entries, not four, and `stg` is index 1. An empty entry in the middle still counts,
/// so `"sys\0\0stg\0"` puts `stg` at index 2, where the tree's own string-list index puts it.
fn name_index(list: &[u8], want: &[u8]) -> Option<usize> {
    let list = list.strip_suffix(&[0]).unwrap_or(list);
    list.split(|&b| b == 0).position(|s| s == want)
}

mod specifiers;
pub use specifiers::{DeviceProperties, DeviceSpecifier, DeviceSpecifiers};

// The Kani proofs, compiled only by `cargo kani`.
#[cfg(kani)]
mod verification;

#[cfg(test)]
mod tests;
