//! **Why the crate refused**: its one error type, shared by the tree readers and the clock word.

use core::convert::Infallible;

/// Why a tree reader, [`RegisterWindow::locate`](crate::RegisterWindow::locate), a
/// [`ClockWord`](crate::ClockWord) setter or a step of a walk ([`bring_up`](crate::bring_up))
/// refused.
///
/// One enum for the whole crate. `E` is the error of the caller's phandle lookup, which
/// [`Error::Lookup`] carries as its `source`; a function that calls no lookup answers
/// `Error<Infallible>`, the default, so it is written `Error`.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{ClockWord, DeviceProperties, DeviceSpecifiers, Error};
///
/// // A parent past the six-bit field is refused, not reduced to another parent.
/// assert!(matches!(
///     ClockWord::from_bits(0).with_parent(65),
///     Err(Error::ParentTooWide { parent: 65, .. })
/// ));
///
/// // Three bytes are not even a phandle.
/// let properties = DeviceProperties::new().with_clocks(&[0; 3]);
/// let provider = |_: u32, _: &[u8]| Ok::<Option<&'static [u8]>, ()>(None);
/// let refused = DeviceSpecifiers::new(properties, provider).validate();
/// assert!(matches!(refused, Err(Error::PartialSpecifier { length_bytes: 3, .. })));
/// ```
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Error<E = Infallible> {
    /// The caller's phandle lookup failed. The walk stops at the first failure.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    Lookup {
        /// The lookup's own error.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        source: E,
    },
    /// A property ends inside a specifier: what is left is shorter than a phandle and the cells
    /// its provider declares, so its last specifier is cut short.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    PartialSpecifier {
        /// The property's name in the tree, such as `"clocks"`.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        property: &'static str,
        /// The property's length.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        length_bytes: usize,
    },
    /// A specifier's provider does not have exactly one cell where this crate needs one: a JH7110
    /// provider in `clocks` or `resets` declaring another number, or any provider in an
    /// assigned-clocks list declaring another number or none.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    ProviderNotOneCell {
        /// The property's name in the tree.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        property: &'static str,
        /// The provider's pointer handle, the device tree `phandle`.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        #[doc(alias = "phandle")]
        pointer_handle: u32,
    },
    /// A provider answered no one-word `#clock-cells` or `#reset-cells`, so how long its
    /// specifier is, and where the next one starts, is unknown.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    ProviderCellsUnreadable {
        /// The property's name in the tree.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        property: &'static str,
        /// The provider's pointer handle, the device tree `phandle`.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        #[doc(alias = "phandle")]
        pointer_handle: u32,
    },
    /// `assigned-clock-parents` has more entries than `assigned-clocks`, so a parent pairs with no
    /// clock.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    MoreParentsThanClocks {
        /// How many specifiers `assigned-clocks` holds.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        clock_count: usize,
        /// How many specifiers `assigned-clock-parents` holds.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        parent_count: usize,
    },
    /// `assigned-clocks` names `gmac0_tx` twice.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    DuplicateTransmitClock,
    /// The parent assigned to `gmac0_tx` is neither of its multiplexer's two inputs.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    TransmitParentNotAnInput {
        /// The parent specifier's pointer handle, the device tree `phandle`.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        #[doc(alias = "phandle")]
        pointer_handle: u32,
        /// The parent specifier's clock identifier.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        clock: u32,
    },
    /// The spelling handed over is not one of the window's own, so it names another window.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    SpellingOfAnotherWindow,
    /// The matched node has no `reg` entry.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    RegisterEntriesAbsent,
    /// The matched node carries several windows and no `reg-names`, so no window can be picked by
    /// name.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    RegisterNamesAbsent,
    /// The node's `reg-names` does not name the window asked for.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    RegisterNameNotFound,
    /// The node's `reg-names` names the window at a position past the end of its `reg`.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    RegisterNamePastEntries {
        /// The window's position in `reg-names`.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        index: usize,
        /// How many `reg` entries the node has.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        entry_count: usize,
    },
    /// A clock parent wider than the six-bit multiplexer field.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    ParentTooWide {
        /// The parent asked for.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        parent: u32,
    },
    /// A clock divider wider than the 24-bit divider field.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    DividerTooWide {
        /// The divider asked for.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        divider: u32,
    },
    /// A walk set a clock's enable bit, and the word read back has bit 31 clear: the window has no
    /// gate there, or the write did not land.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    ClockNotEnabled {
        /// The clock's word as the walk read it back.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        clock_word: u32,
    },
    /// A walk cleared a clock's enable bit, and the word read back still has bit 31 set: the write
    /// did not land.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[doc(alias = "gate")]
    #[non_exhaustive]
    ClockNotDisabled {
        /// The clock's word as the walk read it back.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        clock_word: u32,
    },
    /// A walk released a reset, and its status bit did not read released within the walk's bound.
    /// A clock the line needs is off, or the bound is too short for the line.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    ResetNotDeasserted {
        /// The last status word the walk read for this line. With a bound of zero, the walk reads
        /// none after its write, and this is the word it read before.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        status_word: u32,
    },
    /// A walk asserted a reset, and its status bit did not read asserted within the walk's bound.
    /// The bound is too short for the line.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    ResetNotAsserted {
        /// The last status word the walk read for this line. With a bound of zero, the walk reads
        /// none after its write, and this is the word it read before.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        status_word: u32,
    },
    /// A plan names a clock past its domain's clocks, so it has no word to write.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    ClockOutsideDomain {
        /// The clock's number.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        clock: u32,
    },
    /// A plan names a reset past its domain's resets, so it has no bit to clear.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    ResetOutsideDomain {
        /// The reset's number.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        reset: u32,
    },
    /// A node names a specifier this crate makes no step of
    /// ([`DeviceSpecifier::Other`](crate::DeviceSpecifier::Other)): another provider's, or a number
    /// with no register word.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[non_exhaustive]
    SpecifierNotAStep {
        /// The specifier's pointer handle, the device tree `phandle`.
        ///
        /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
        #[doc(alias = "phandle")]
        pointer_handle: u32,
    },
    /// The device has no rated clock.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    NoRatedClock,
    /// The caller does not hold the system window, [`WindowName::System`](crate::WindowName::System).
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`). Considered `WindowNotHeld { window }`, which did not give the two
    /// window causes separate variants.
    SystemWindowNotHeld,
    /// The caller does not hold the system controller window,
    /// [`WindowName::SystemController`](crate::WindowName::SystemController).
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`). Considered `SysconWindowNotHeld`; the window keeps its own name.
    SystemControllerWindowNotHeld,
    /// `bus_root` selects PLL2 (phase-locked loop 2) and `DACPD` and `DSMPD` differ in the syscon
    /// word `word`, which names neither integer nor fractional mode. Nothing is stored.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`). Considered `PhaseLockedLoop2RateUnknown`, one variant for both causes,
    /// which would not say which fault the word has.
    #[non_exhaustive]
    PhaseLockedLoop2ModeInvalid {
        /// The syscon's word at `0x2c`, as read.
        ///
        /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
        word: u32,
    },
    /// `bus_root` selects PLL2 (phase-locked loop 2) and `FBDIV` is zero in the syscon word `word`,
    /// whose `DACPD` and `DSMPD` agree. Nothing is stored.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`). Considered `PhaseLockedLoop2RateUnknown`, one variant for both causes,
    /// which would not say which fault the word has.
    #[non_exhaustive]
    PhaseLockedLoop2FeedbackDividerZero {
        /// The syscon's word at `0x2c`, as read.
        ///
        /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
        word: u32,
    },
    /// Even the largest divider runs the clock faster than asked.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    NoRateAtOrBelow,
    /// The index is at or past the device's own clocks or resets.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`). Considered separate clock and reset variants and
    /// `IndexPastTheDevicesOwn`. The index is a `usize`, matching the device's steps.
    #[non_exhaustive]
    IndexOutOfRange {
        /// The index asked for.
        ///
        /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`). The argument's own name.
        index: usize,
    },
    /// No transmit parent was stated for an Ethernet port, and the crate picks none silently.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    NoTransmitParent,
    /// `assigned-clocks` names the transmit clock of `gmac1` twice.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    DuplicateGmac1TransmitClock,
    /// The parent assigned to the transmit clock of `gmac1` is neither of its two inputs.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    #[non_exhaustive]
    Gmac1TransmitParentNotAnInput {
        /// The parent specifier's pointer handle, the device tree `phandle`.
        ///
        /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
        #[doc(alias = "phandle")]
        pointer_handle: u32,
        /// The parent specifier's clock identifier.
        ///
        /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
        clock: u32,
    },
}

impl<E> Error<E> {
    /// Write the message of a device-table refusal; write nothing for another variant, which
    /// `fmt` handles itself.
    fn device_refusal(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::NoRatedClock => f.write_str("the device has no rated clock"),
            Error::SystemWindowNotHeld => f.write_str("the caller does not hold the system window"),
            Error::SystemControllerWindowNotHeld => {
                f.write_str("the caller does not hold the system controller window")
            }
            Error::PhaseLockedLoop2ModeInvalid { word } => {
                write!(f, "the syscon word {word:#010x} names no valid PLL2 mode")
            }
            Error::PhaseLockedLoop2FeedbackDividerZero { word } => {
                write!(
                    f,
                    "the syscon word {word:#010x} has a PLL2 feedback divider of zero"
                )
            }
            Error::NoRateAtOrBelow => {
                f.write_str("even the largest divider runs the clock faster than asked")
            }
            Error::IndexOutOfRange { index } => {
                write!(f, "index {index} is past the device's own clocks or resets")
            }
            Error::NoTransmitParent => {
                f.write_str("no transmit parent was stated for the Ethernet port")
            }
            Error::DuplicateGmac1TransmitClock => {
                f.write_str("the transmit clock of gmac1 is assigned twice")
            }
            Error::Gmac1TransmitParentNotAnInput {
                pointer_handle,
                clock,
            } => write!(
                f,
                "clock {clock} of provider {pointer_handle:#x} is not an input of the transmit clock of gmac1"
            ),
            _ => Ok(()),
        }
    }
}

impl<E: core::fmt::Display> core::fmt::Display for Error<E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::Lookup { source } => write!(f, "the pointer_handle lookup failed: {source}"),
            Error::PartialSpecifier {
                property,
                length_bytes,
            } => write!(
                f,
                "property {property} is {length_bytes} bytes, not a whole number of specifiers"
            ),
            Error::ProviderNotOneCell {
                property,
                pointer_handle,
            } => write!(
                f,
                "the provider {pointer_handle:#x} of property {property} does not have exactly one cell"
            ),
            Error::ProviderCellsUnreadable {
                property,
                pointer_handle,
            } => write!(
                f,
                "the provider {pointer_handle:#x} of property {property} gives no one-word cell count"
            ),
            Error::MoreParentsThanClocks {
                clock_count,
                parent_count,
            } => write!(
                f,
                "assigned-clock-parents has {parent_count} entries for {clock_count} assigned clocks"
            ),
            Error::DuplicateTransmitClock => {
                f.write_str("the transmit clock of gmac0 is assigned twice")
            }
            Error::TransmitParentNotAnInput {
                pointer_handle,
                clock,
            } => write!(
                f,
                "clock {clock} of provider {pointer_handle:#x} is not an input of the transmit clock of gmac0"
            ),
            Error::SpellingOfAnotherWindow => {
                f.write_str("the spelling is not one of the window's own")
            }
            Error::RegisterEntriesAbsent => f.write_str("the node has no reg entry"),
            Error::RegisterNamesAbsent => {
                f.write_str("the node carries several windows and no reg-names")
            }
            Error::RegisterNameNotFound => f.write_str("reg-names does not name the window"),
            Error::RegisterNamePastEntries { index, entry_count } => write!(
                f,
                "reg-names puts the window at position {index}, past the {entry_count} reg entries"
            ),
            Error::ParentTooWide { parent } => {
                write!(
                    f,
                    "parent {parent} does not fit the six-bit multiplexer field"
                )
            }
            Error::DividerTooWide { divider } => {
                write!(f, "divider {divider} does not fit the 24-bit divider field")
            }
            Error::ClockNotEnabled { clock_word } => write!(
                f,
                "the clock word reads {clock_word:#010x} after its enable, with bit 31 clear"
            ),
            Error::ClockNotDisabled { clock_word } => write!(
                f,
                "the clock word reads {clock_word:#010x} after its gate, with bit 31 set"
            ),
            Error::ResetNotDeasserted { status_word } => write!(
                f,
                "the reset did not read released; its status word last read {status_word:#010x}"
            ),
            Error::ResetNotAsserted { status_word } => write!(
                f,
                "the reset did not read asserted; its status word last read {status_word:#010x}"
            ),
            Error::ClockOutsideDomain { clock } => {
                write!(f, "clock {clock} is past its domain's clocks")
            }
            Error::ResetOutsideDomain { reset } => {
                write!(f, "reset {reset} is past its domain's resets")
            }
            Error::SpecifierNotAStep { pointer_handle } => write!(
                f,
                "the specifier of provider {pointer_handle:#x} names no clock or reset this crate can take"
            ),
            Error::NoRatedClock
            | Error::SystemWindowNotHeld
            | Error::SystemControllerWindowNotHeld
            | Error::PhaseLockedLoop2ModeInvalid { .. }
            | Error::PhaseLockedLoop2FeedbackDividerZero { .. }
            | Error::NoRateAtOrBelow
            | Error::IndexOutOfRange { .. }
            | Error::NoTransmitParent
            | Error::DuplicateGmac1TransmitClock
            | Error::Gmac1TransmitParentNotAnInput { .. } => self.device_refusal(f),
        }
    }
}

impl<E: core::error::Error + 'static> core::error::Error for Error<E> {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Error::Lookup { source } => Some(source),
            _ => None,
        }
    }
}
