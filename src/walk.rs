//! **Carrying a plan out**: the register trait a caller implements, one walk for each plan shape,
//! and what a walk answers.
//!
//! A walk takes a plan's steps in order. For a clock it reads the clock's word, writes it back with
//! [`CLOCK_ENABLE`] set or clear, and reads it again, stopping when bit 31 reads the wrong way. For
//! a parent it reads the word and writes it back with the parent field replaced. For a reset it
//! reads the status word, clears or sets the line's bit in the assert word, and reads the status
//! word again until the line reads released ([`is_deasserted`]) or asserted, or the caller's bound
//! runs out. It stops at the first failure and leaves the steps before it as they are, and its error
//! names the step.
//!
//! [`bring_up`] walks a bring-up [`Plan`]; [`tear_down`] walks a [`TearDownPlan`], whose resets
//! are asserted before its clocks are gated. The direction is part of each plan's type, so each
//! walk takes only its own: a bring-up plan given to [`tear_down`] does not compile.
//!
//! NetBSD's `jh7110_clkc_reset_set` is the one BSD that waits: it changes the reset bit by a read
//! and a write of the assert word, then reads the status word up to `JH7110_RESET_RETRIES` times,
//! a count of reads with no clock, and answers `ETIMEDOUT` when the bit never moves
//! (\[netbsd-jh7110-clkc\]). OpenBSD's `stfclock_enable_jh7110_sys` sets bit 31 with `HSET4` and
//! `stfclock_reset_jh7110_sys` clears the reset bit, and neither waits nor answers
//! (\[openbsd-stfclock\]); the order lives in each driver, as `stfrng_attach` enables both clocks
//! before it releases the reset (\[openbsd-stfrng\]). Here the order is the plan's, the wait is
//! NetBSD's count, and the walk also reads each clock word back, which none of them does, so a
//! clock that did not start is named where it failed and not as a reset that never released.
//!
//! [netbsd-jh7110-clkc]: https://github.com/NetBSD/src/blob/9a62250b4c30ec850d171e8ebbdd8e605c902e13/sys/arch/riscv/starfive/jh7110_clkc.c
//! [openbsd-stfclock]: https://github.com/openbsd/src/blob/67bfa48e18f3f4f81c6fac4fde6b56b5a5ffc2c1/sys/arch/riscv64/dev/stfclock.c
//! [openbsd-stfrng]: https://github.com/openbsd/src/blob/67bfa48e18f3f4f81c6fac4fde6b56b5a5ffc2c1/sys/arch/riscv64/dev/stfrng.c

use core::convert::Infallible;

use crate::*;

/// **32-bit access to one domain's register window**, at a byte offset from its base: what a walk
/// needs. `D` is its marker type, so an STG plan reaches only the STG window; a caller with all
/// three implements it three times on one type. It ties one window to one domain at compile time,
/// while [`Registers`] picks one at run time for the device table; the names are easily confused.
///
/// On a board, `read` and `write` are volatile 32-bit accesses at the base plus `offset`; tests use
/// a register file (`examples/entropy_bring_up.rs`). `read` takes `&mut self` because it reaches
/// the device. Neither can fail: a mapped window always answers. Its shape is `jh7110_entropy`'s
/// `sequence::RegisterAccess`; NetBSD uses `bus_space_read_4` and `bus_space_write_4`.
///
/// # Contract
///
/// - Each [`read`](Self::read) and [`write`](Self::write) is one 32-bit access at the window's base
///   plus `offset`, made when the call is made: never merged with another, split, repeated, dropped,
///   or reordered against any other access to the window. A walk polls a status word until it
///   changes, and a read merged with the one before it never sees the change. Volatile accesses to
///   a device mapping meet this.
/// - The caller holds the window alone for the length of each call. A reset's assert word carries
///   31 other lines, and the walk changes it by a read and a write, so another writer between the
///   two loses its change or has its line released.
/// - Every `offset` a walk passes is a multiple of 4 that [`Domain::clock_offset`] or
///   [`Domain::reset_bit`] answered for `D`'s domain.
///
/// # Examples
///
/// A window of another domain does not take an STG plan:
///
/// ```compile_fail,E0277
/// use jh7110_clock_and_reset::{bring_up, AlwaysOn, RegisterAccess, ENTROPY_BRING_UP, SYSTEM_TOP_GROUP};
///
/// struct AlwaysOnWindow;
/// impl RegisterAccess<AlwaysOn> for AlwaysOnWindow {
///     fn read(&mut self, _offset: u32) -> u32 { 0 }
///     fn write(&mut self, _offset: u32, _value: u32) {}
/// }
///
/// let _ = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut AlwaysOnWindow, 1000);
/// ```
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
pub trait RegisterAccess<D> {
    /// Read the 32-bit register at `offset` bytes from the window's base.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    fn read(&mut self, offset: u32) -> u32;
    /// Write `value` to the 32-bit register at `offset` bytes from the window's base.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    fn write(&mut self, offset: u32, value: u32);
}

/// **32-bit access to the registers of the windows a caller holds**, one word at a time. A host
/// test implements it over arrays; the caller over its mapped pages.
///
/// `RegisterAccess<D>` ties one window to one domain at compile time, so a plan walk reaches only
/// `D`'s window. This trait picks a window at run time by [`WindowName`], for the device table, so
/// one caller type can serve both; the two names are easily confused. On a concrete type with both,
/// `Registers::read(&mut windows, ..)` or a generic `&mut impl Registers` is needed: both are in scope.
///
/// # Contract
///
/// - Each [`read`](Self::read) and [`write`](Self::write) is one 32-bit access, made when the call
///   is made: never merged, split, repeated, dropped, or reordered against any other access. A walk
///   polls a status word until it changes, and it enables clocks before it releases resets, which
///   may be in another window.
/// - The caller holds the windows alone for the length of each [`Device`] call. A reset's assert
///   word carries other devices' lines, and a walk changes it by a read and a write, so another
///   writer between the two loses its change.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{Registers, WindowName};
///
/// struct Held;
/// impl Registers for Held {
///     fn is_held(&self, _window: WindowName) -> bool { true }
///     fn read(&mut self, _window: WindowName, _offset: u32) -> u32 { 0 }
///     fn write(&mut self, _window: WindowName, _offset: u32, _value: u32) {}
/// }
/// assert!(Held.is_held(WindowName::System));
/// ```
///
/// Name: ratified 2026-12-23 (calef, `nifeos/record#782`).
pub trait Registers {
    /// Whether the caller holds `window`. A device drawing on a window it does not hold is a
    /// device it does not serve. [`WindowName`] is `#[non_exhaustive]`, so an implementation that
    /// matches it needs a wildcard arm, which answers `false` for a window it does not hold.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{Registers, WindowName};
    ///
    /// struct NoneHeld;
    /// impl Registers for NoneHeld {
    ///     fn is_held(&self, _window: WindowName) -> bool { false }
    ///     fn read(&mut self, _window: WindowName, _offset: u32) -> u32 { 0 }
    ///     fn write(&mut self, _window: WindowName, _offset: u32, _value: u32) {}
    /// }
    /// assert!(!NoneHeld.is_held(WindowName::AlwaysOn));
    /// ```
    ///
    /// Name: ratified 2026-12-23 (calef, `nifeos/record#782`).
    fn is_held(&self, window: WindowName) -> bool;
    /// The word at byte `offset` of `window`, below [`WINDOW_USED_BYTES`] and 4-aligned.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{Registers, WindowName};
    ///
    /// struct Zero;
    /// impl Registers for Zero {
    ///     fn is_held(&self, _window: WindowName) -> bool { true }
    ///     fn read(&mut self, _window: WindowName, _offset: u32) -> u32 { 0 }
    ///     fn write(&mut self, _window: WindowName, _offset: u32, _value: u32) {}
    /// }
    /// assert_eq!(Zero.read(WindowName::System, 0), 0);
    /// ```
    ///
    /// Name: ratified 2026-12-23 (calef, `nifeos/record#782`).
    fn read(&mut self, window: WindowName, offset: u32) -> u32;
    /// Store `value` at byte `offset` of `window`, below [`WINDOW_USED_BYTES`] and 4-aligned.
    /// Never called for the syscon.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{Registers, WindowName};
    ///
    /// struct Memory(u32);
    /// impl Registers for Memory {
    ///     fn is_held(&self, _window: WindowName) -> bool { true }
    ///     fn read(&mut self, _window: WindowName, _offset: u32) -> u32 { self.0 }
    ///     fn write(&mut self, _window: WindowName, _offset: u32, value: u32) { self.0 = value; }
    /// }
    /// let mut memory = Memory(0);
    /// memory.write(WindowName::AlwaysOn, 0x14, 7);
    /// assert_eq!(memory.read(WindowName::AlwaysOn, 0x14), 7);
    /// ```
    ///
    /// Name: ratified 2026-12-23 (calef, `nifeos/record#782`).
    fn write(&mut self, window: WindowName, offset: u32, value: u32);
}

// A caller that implements `Registers` once can call both the device table and every plan walk.
// On a concrete type implementing both traits, `read` and `write` need
// `Registers::read(&mut windows, ..)` or a generic `&mut impl Registers`, since both traits are in
// scope.

impl<R: Registers + ?Sized> RegisterAccess<SystemTopGroup> for R {
    fn read(&mut self, offset: u32) -> u32 {
        Registers::read(self, WindowName::SystemTopGroup, offset)
    }
    fn write(&mut self, offset: u32, value: u32) {
        Registers::write(self, WindowName::SystemTopGroup, offset, value);
    }
}

impl<R: Registers + ?Sized> RegisterAccess<System> for R {
    fn read(&mut self, offset: u32) -> u32 {
        Registers::read(self, WindowName::System, offset)
    }
    fn write(&mut self, offset: u32, value: u32) {
        Registers::write(self, WindowName::System, offset, value);
    }
}

impl<R: Registers + ?Sized> RegisterAccess<AlwaysOn> for R {
    fn read(&mut self, offset: u32) -> u32 {
        Registers::read(self, WindowName::AlwaysOn, offset)
    }
    fn write(&mut self, offset: u32, value: u32) {
        Registers::write(self, WindowName::AlwaysOn, offset, value);
    }
}

/// **What a device's bring-up did**, counted.
///
/// The counts are `usize`: a plan of 256 or more clocks or resets cannot overflow them.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::Counts;
///
/// let counts = Counts::default();
/// assert_eq!(counts.clocks_in_plan, 0);
/// assert!(!counts.already_up);
/// ```
///
/// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub struct Counts {
    /// `EnableClock` steps in the plan.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    pub clocks_in_plan: usize,
    /// Of those, the clocks whose enable bit read back set.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    pub clocks_running: usize,
    /// `DeassertReset` steps in the plan.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    pub resets_in_plan: usize,
    /// Of those, the resets that read released within the poll bound.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    pub resets_released: usize,
    /// Steps whose identifier the domain rejected, or whose parent is too wide, and so never
    /// stored.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    pub steps_refused: usize,
    /// Every clock read enabled, every parent read as the plan's, and every reset read released
    /// before the walk wrote it.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    pub already_up: bool,
}

/// What a step does, with its domain spent: the identifier it names, as its domain numbers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    EnableClock(u32),
    SelectParent,
    DeassertReset(u32),
}

/// The kind of `step`, matching every variant of this crate's own [`Step`].
pub(crate) fn kind<D>(step: &Step<D>) -> Kind {
    match *step {
        Step::EnableClock(clock) => Kind::EnableClock(clock.index()),
        Step::SelectParent { .. } => Kind::SelectParent,
        Step::DeassertReset(reset) => Kind::DeassertReset(reset.index()),
    }
}

impl Counts {
    /// Count one step the walk took or refused, by the device table's rule: a refused step
    /// (`ClockOutsideDomain`, `ResetOutsideDomain` or `ParentTooWide`) increments `steps_refused` alone
    /// and leaves `target_state_held` as it was; any other step updates `target_state_held` and
    /// its kind's counts.
    pub(crate) fn count<E>(
        &mut self,
        kind: Kind,
        taken: &Result<bool, Error<E>>,
        target_state_held: &mut bool,
    ) {
        let refused = matches!(
            taken,
            Err(Error::ClockOutsideDomain { .. }
                | Error::ResetOutsideDomain { .. }
                | Error::ParentTooWide { .. })
        );
        if refused {
            self.steps_refused += 1;
            return;
        }
        *target_state_held &= matches!(taken, Ok(true));
        match kind {
            Kind::EnableClock(_) => {
                self.clocks_in_plan += 1;
                if taken.is_ok() {
                    self.clocks_running += 1;
                }
            }
            Kind::DeassertReset(_) => {
                self.resets_in_plan += 1;
                if taken.is_ok() {
                    self.resets_released += 1;
                }
            }
            Kind::SelectParent => {}
        }
    }
}

/// **What a walk that finished answers**: how many steps it took, and whether everything was up
/// before the walk wrote it.
///
/// It is `#[non_exhaustive]` and its fields are private, so a later release can report more
/// without a breaking change.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct BringUp {
    steps_taken: usize,
    was_already_up: bool,
}

impl BringUp {
    /// How many steps the walk took: every step of the plan.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn steps_taken(&self) -> usize {
        self.steps_taken
    }

    /// **Whether the device was up before the walk**: every clock word read enabled, every
    /// multiplexer field read as the parent its step names, and every reset read released on the
    /// walk's first read of it, which comes before the walk's write to that word. A plan of no
    /// steps answers true.
    ///
    /// Firmware that has already brought a device up leaves it so: the vendor U-Boot loads its
    /// boot script from the microSD card, and a walk of that slot's plan then answers true.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn was_already_up(&self) -> bool {
        self.was_already_up
    }
}

/// **What a teardown that finished answers**: how many steps it took, and whether everything the
/// plan names was already down before the walk wrote it.
///
/// It is `#[non_exhaustive]` and its fields are private, so a later release can report more
/// without a breaking change.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct TearDown {
    steps_taken: usize,
    was_already_down: bool,
}

impl TearDown {
    /// How many steps the walk took: every step of the plan.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn steps_taken(&self) -> usize {
        self.steps_taken
    }

    /// **Whether the device was down before the walk**: every clock the plan gates read gated, and
    /// every reset it asserts read asserted, on the walk's first read of it, which comes before the
    /// walk's write to that word. A [`TearDownPlan`] holds only gates and asserts, so this is a
    /// statement about the device and not about the steps. A plan of no steps answers true.
    ///
    /// A device a previous teardown left down, or one firmware never brought up, answers true.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn was_already_down(&self) -> bool {
        self.was_already_down
    }
}

/// **Why a bring-up stopped, and at which step, with the counts it reached.** For a plan walk,
/// the steps before [`step_index`](Self::step_index) were taken and left as they are; the walk
/// undoes nothing. For [`Device::bring_up`], the walk went on after a first failure and
/// [`step_index`](Self::step_index) names it, or the missing parent step. The step it names may
/// have written its word: a clock that did not read enabled, or a reset that did not read
/// released.
///
/// `E` is the error of the caller's phandle lookup, for the walk of a node's specifiers; the
/// other walks answer `BringUpError<Infallible>`, the default, written `BringUpError`. A teardown
/// answers a [`TearDownError`] instead, so an error of one direction does not pass for the other.
/// Every refusal of a walk has a step, so the step sits beside the error.
///
/// # Examples
///
/// A reset that never reads released stops the TRNG's walk at step 2, after its two clocks:
///
/// ```
/// use jh7110_clock_and_reset::{
///     bring_up, Error, RegisterAccess, SystemTopGroup, ENTROPY_BRING_UP, SYSTEM_TOP_GROUP,
/// };
///
/// struct Stuck([u32; 64]);
/// impl RegisterAccess<SystemTopGroup> for Stuck {
///     fn read(&mut self, offset: u32) -> u32 { self.0[offset as usize / 4] }
///     fn write(&mut self, offset: u32, value: u32) { self.0[offset as usize / 4] = value; }
/// }
/// let refused = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut Stuck([0; 64]), 1000)
///     .expect_err("the status word never sets bit 3");
/// assert_eq!(refused.step_index(), 2);
/// assert_eq!(refused.counts().clocks_running, 2);
/// assert!(matches!(refused.error(), Error::ResetNotDeasserted { status_word: 0, .. }));
/// ```
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BringUpError<E = Infallible> {
    step_index: usize,
    error: Error<E>,
    counts: Counts,
}

impl<E> BringUpError<E> {
    /// The error of a bring-up that failed at `step_index` with `error` and `counts`.
    pub(crate) const fn new(step_index: usize, error: Error<E>, counts: Counts) -> Self {
        BringUpError {
            step_index,
            error,
            counts,
        }
    }

    /// The index of the step that stopped the walk. For a plan walk, it is the step that stopped
    /// it, and every step before it was taken; [`counts`](Self::counts) counts through that one. For
    /// [`Device::bring_up`], it is the first step that failed, by its index in the device's parts in
    /// order, after which the walk went on; a missing parent's index is 3 for `gmac0`, 2 for `gmac1`.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn step_index(&self) -> usize {
        self.step_index
    }

    /// Why the step stopped the walk. For a plan walk, the steps before
    /// [`step_index`](Self::step_index) were taken; for [`Device::bring_up`], the walk went on after
    /// the first failure, and `Err` is exactly a kept first failure or a port with no stated parent.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn error(&self) -> &Error<E> {
        &self.error
    }

    /// Why the step stopped the walk, by value; [`step_index`](Self::step_index) and
    /// [`counts`](Self::counts) say where and how far.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub fn into_error(self) -> Error<E> {
        self.error
    }

    /// **What the walk counted**: for a plan walk, the steps up to and including the one that
    /// stopped it, so `clocks_in_plan` and `resets_in_plan` count the steps the walk reached and
    /// not the rest of the plan; for [`Device::bring_up`], the finished [`Counts`] of the whole
    /// walk, where the plan counts are every step that was not refused. An Ethernet port with no
    /// stated transmit parent ran no step, so this is [`Counts::default`] and [`step_index`](Self::step_index)
    /// is the index the missing parent step takes (3 for `gmac0`, 2 for `gmac1`).
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`). The name is from the devices crate.
    #[must_use]
    pub const fn counts(&self) -> Counts {
        self.counts
    }
}

impl<E: core::fmt::Display> core::fmt::Display for BringUpError<E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "the bring-up failed at step {}: {}",
            self.step_index, self.error
        )
    }
}

impl<E: core::error::Error + 'static> core::error::Error for BringUpError<E> {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        Some(&self.error)
    }
}

/// **Why a teardown stopped, and at which step.** The steps before
/// [`step_index`](Self::step_index) were taken and left as they are; the walk undoes nothing. The
/// step it names may have written its word: a clock that did not read disabled, or a reset that
/// did not read asserted.
///
/// It has the shape of [`BringUpError`] and is a type of its own, as a [`TearDownPlan`] is beside
/// a [`Plan`], so an error of one direction does not pass for the other. `E` is the error of a
/// lookup, as in [`BringUpError`]; the teardown walks answer `TearDownError<Infallible>`, the
/// default, written `TearDownError`.
///
/// # Examples
///
/// A reset that never reads asserted stops the TRNG's teardown at step 0, before its clocks:
///
/// ```
/// use jh7110_clock_and_reset::{
///     tear_down, Error, RegisterAccess, SystemTopGroup, ENTROPY_TEAR_DOWN, SYSTEM_TOP_GROUP,
/// };
///
/// struct Stuck([u32; 64]);
///
/// impl RegisterAccess<SystemTopGroup> for Stuck {
///     fn read(&mut self, offset: u32) -> u32 {
///         self.0[offset as usize / 4]
///     }
///     fn write(&mut self, offset: u32, value: u32) {
///         self.0[offset as usize / 4] = value;
///     }
/// }
///
/// // The status word reads every line released, and never changes.
/// let mut window = Stuck([0; 64]);
/// window.0[0x78 / 4] = u32::MAX;
/// let refused = tear_down(&SYSTEM_TOP_GROUP, ENTROPY_TEAR_DOWN, &mut window, 1000)
///     .expect_err("the status word never clears bit 3");
/// assert_eq!(refused.step_index(), 0);
/// assert!(matches!(refused.error(), Error::ResetNotAsserted { .. }));
/// ```
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TearDownError<E = Infallible> {
    step_index: usize,
    error: Error<E>,
}

impl<E> TearDownError<E> {
    /// The error of a teardown that `stopped` at a step.
    fn stopped((step_index, error): (usize, Error<E>)) -> Self {
        TearDownError { step_index, error }
    }

    /// The index of the step that stopped the walk, counted from zero in the order the plan
    /// gives its steps. Every step before it was taken.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn step_index(&self) -> usize {
        self.step_index
    }

    /// Why the step stopped the walk.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub const fn error(&self) -> &Error<E> {
        &self.error
    }

    /// Why the step stopped the walk, by value.
    ///
    /// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
    #[must_use]
    pub fn into_error(self) -> Error<E> {
        self.error
    }
}

impl<E: core::fmt::Display> core::fmt::Display for TearDownError<E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "the teardown stopped at step {}: {}",
            self.step_index, self.error
        )
    }
}

impl<E: core::error::Error + 'static> core::error::Error for TearDownError<E> {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        Some(&self.error)
    }
}

/// **Take one bring-up step of the domain `D`**, and answer whether what it touches read up
/// before the walk wrote it.
pub(crate) fn take_step<D, R, E>(
    domain: &Domain<D>,
    step: Step<D>,
    registers: &mut R,
    maximum_status_reads: u32,
) -> Result<bool, Error<E>>
where
    R: RegisterAccess<D> + ?Sized,
{
    match step {
        Step::EnableClock(clock) => {
            let Some(offset) = domain.clock_offset(clock) else {
                return Err(Error::ClockOutsideDomain {
                    clock: clock.index(),
                });
            };
            let found = ClockWord::from_bits(registers.read(offset));
            registers.write(offset, found.with_enable(true).to_bits());
            let read_back = ClockWord::from_bits(registers.read(offset));
            if !read_back.is_enabled() {
                return Err(Error::ClockNotEnabled {
                    clock_word: read_back.to_bits(),
                });
            }
            Ok(found.is_enabled())
        }
        Step::SelectParent { clock, parent } => {
            let Some(offset) = domain.clock_offset(clock) else {
                return Err(Error::ClockOutsideDomain {
                    clock: clock.index(),
                });
            };
            let found = ClockWord::from_bits(registers.read(offset));
            let Ok(word) = found.with_parent(parent) else {
                return Err(Error::ParentTooWide { parent });
            };
            registers.write(offset, word.to_bits());
            Ok(word == found)
        }
        Step::DeassertReset(reset) => {
            let Some(bit) = domain.reset_bit(reset) else {
                return Err(Error::ResetOutsideDomain {
                    reset: reset.index(),
                });
            };
            let mut status_word = registers.read(bit.status_offset);
            let found = is_deasserted(status_word, bit.mask);
            let assert_word = registers.read(bit.assert_offset);
            registers.write(bit.assert_offset, assert_word & !bit.mask);
            for _ in 0..maximum_status_reads {
                status_word = registers.read(bit.status_offset);
                if is_deasserted(status_word, bit.mask) {
                    return Ok(found);
                }
            }
            Err(Error::ResetNotDeasserted { status_word })
        }
    }
}

/// **Take one teardown step of the domain `D`**, and answer whether what it touches read down
/// before the walk wrote it.
fn take_tear_down_step<D, R, E>(
    domain: &Domain<D>,
    step: TearDownStep<D>,
    registers: &mut R,
    maximum_status_reads: u32,
) -> Result<bool, Error<E>>
where
    R: RegisterAccess<D> + ?Sized,
{
    match step {
        TearDownStep::AssertReset(reset) => {
            let Some(bit) = domain.reset_bit(reset) else {
                return Err(Error::ResetOutsideDomain {
                    reset: reset.index(),
                });
            };
            let mut status_word = registers.read(bit.status_offset);
            let found = !is_deasserted(status_word, bit.mask);
            let assert_word = registers.read(bit.assert_offset);
            registers.write(bit.assert_offset, assert_word | bit.mask);
            for _ in 0..maximum_status_reads {
                status_word = registers.read(bit.status_offset);
                if !is_deasserted(status_word, bit.mask) {
                    return Ok(found);
                }
            }
            Err(Error::ResetNotAsserted { status_word })
        }
        TearDownStep::DisableClock(clock) => {
            let Some(offset) = domain.clock_offset(clock) else {
                return Err(Error::ClockOutsideDomain {
                    clock: clock.index(),
                });
            };
            let found = ClockWord::from_bits(registers.read(offset));
            registers.write(offset, found.with_enable(false).to_bits());
            let read_back = ClockWord::from_bits(registers.read(offset));
            if read_back.is_enabled() {
                return Err(Error::ClockNotDisabled {
                    clock_word: read_back.to_bits(),
                });
            }
            Ok(!found.is_enabled())
        }
    }
}

/// What a walk has done so far: the steps taken, whether each read in its target state before the
/// walk wrote it, and the counts of a bring-up.
struct Progress {
    steps_taken: usize,
    target_state_held: bool,
    counts: Counts,
}

impl Progress {
    fn new() -> Self {
        Progress {
            steps_taken: 0,
            target_state_held: true,
            counts: Counts::default(),
        }
    }

    /// Count a bring-up step the walk took, or answer the error that stopped the walk with the
    /// counts at the stop.
    fn record<E>(
        &mut self,
        kind: Kind,
        taken: Result<bool, Error<E>>,
    ) -> Result<(), BringUpError<E>> {
        let step_index = self.steps_taken;
        self.counts.count(kind, &taken, &mut self.target_state_held);
        match taken {
            Ok(_) => {
                self.steps_taken += 1;
                Ok(())
            }
            Err(error) => {
                self.counts.already_up = self.target_state_held
                    && self.counts.clocks_in_plan + self.counts.resets_in_plan > 0;
                Err(BringUpError::new(step_index, error, self.counts))
            }
        }
    }

    /// Answer an error that belongs to no step: it changes no count, sets `target_state_held` to
    /// false and leaves `already_up` false.
    fn stop_without_step<E>(&mut self, error: Error<E>) -> BringUpError<E> {
        self.target_state_held = false;
        self.counts.already_up = false;
        BringUpError::new(self.steps_taken, error, self.counts)
    }

    /// Count a teardown step the walk took, or answer its index with the error that stopped it.
    fn record_tear_down<E>(
        &mut self,
        taken: Result<bool, Error<E>>,
    ) -> Result<(), (usize, Error<E>)> {
        match taken {
            Ok(was_in_target_state) => {
                self.target_state_held &= was_in_target_state;
                self.steps_taken += 1;
                Ok(())
            }
            Err(error) => Err((self.steps_taken, error)),
        }
    }

    const fn finish_bring_up(self) -> BringUp {
        BringUp {
            steps_taken: self.steps_taken,
            was_already_up: self.target_state_held,
        }
    }

    const fn finish_tear_down(self) -> TearDown {
        TearDown {
            steps_taken: self.steps_taken,
            was_already_down: self.target_state_held,
        }
    }
}

/// **Bring a device up by carrying out its plan** in `domain`, through the caller's window.
///
/// The walk takes each step in order through the one `take_step` engine that
/// [`Device::bring_up`] also uses, and writes every other bit of a word as it read it:
///
/// - [`Step::EnableClock`] reads the clock's word, writes it with [`CLOCK_ENABLE`] set and reads it
///   back. A word that reads back with bit 31 clear, as a word with no gate does, stops the walk.
/// - [`Step::SelectParent`] reads the clock's word and writes it with the parent field replaced.
/// - [`Step::DeassertReset`] reads the status word, clears the line's bit in the assert word by a
///   read and a write, then reads the status word at most `maximum_status_reads` times until the line reads
///   released ([`is_deasserted`]). With a `maximum_status_reads` of zero it reads no status after its write and
///   reports the line not released.
///
/// The bound is a count of reads, as NetBSD's `JH7110_RESET_RETRIES` is (1000 reads,
/// \[netbsd-jh7110-clkc\]); the crate has no clock. Every step is idempotent, so a second call
/// after the cause of a failure is fixed takes the same steps again. The walk never undoes a
/// failure: a caller that wants the reverse walks a [`TearDownPlan`] with [`tear_down`].
///
/// [netbsd-jh7110-clkc]: https://github.com/NetBSD/src/blob/9a62250b4c30ec850d171e8ebbdd8e605c902e13/sys/arch/riscv/starfive/jh7110_clkc.c
///
/// # Errors
///
/// A [`BringUpError`] naming the step that stopped the walk, whose error is one of:
///
/// - [`Error::ClockOutsideDomain`] or [`Error::ResetOutsideDomain`] for an identifier past
///   `domain`'s counts, before any access for that step;
/// - [`Error::ParentTooWide`] for a parent past the six-bit field, after the read and before the
///   write;
/// - [`Error::ClockNotEnabled`] with the word read back, or [`Error::ResetNotDeasserted`] with the
///   last status word read (with a `maximum_status_reads` of zero, the one read before the write).
///
/// # Examples
///
/// `examples/entropy_bring_up.rs` brings the TRNG up through a register file in memory, and
/// [`BringUpError`] shows a reset that never releases.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "deassert")]
pub fn bring_up<D, R>(
    domain: &Domain<D>,
    plan: Plan<'_, D>,
    registers: &mut R,
    maximum_status_reads: u32,
) -> Result<BringUp, BringUpError>
where
    R: RegisterAccess<D> + ?Sized,
{
    let mut progress = Progress::new();
    for &step in plan.steps() {
        progress.record(
            kind(&step),
            take_step(domain, step, registers, maximum_status_reads),
        )?;
    }
    Ok(progress.finish_bring_up())
}

/// **Bring `gmac0` up by carrying out its plan**, through the caller's SYS and always-on windows.
///
/// Each step of [`Gmac0BringUp::steps`] goes to its own domain's window, in that order, and is
/// taken as [`bring_up`] takes it. The step index counts across both domains: with no transmit
/// parent, steps 0 to 2 are the SYS clocks and steps 6 and 7 the resets.
///
/// # Errors
///
/// As [`bring_up`]'s.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "gmac0")]
pub fn bring_up_gmac0<R>(
    plan: &Gmac0BringUp,
    registers: &mut R,
    maximum_status_reads: u32,
) -> Result<BringUp, BringUpError>
where
    R: RegisterAccess<System> + RegisterAccess<AlwaysOn> + ?Sized,
{
    let mut progress = Progress::new();
    for step in plan.steps() {
        let (step_kind, taken) = match step {
            Gmac0Step::System(step) => (
                kind(&step),
                take_step(&SYSTEM, step, registers, maximum_status_reads),
            ),
            Gmac0Step::AlwaysOn(step) => (
                kind(&step),
                take_step(&ALWAYS_ON, step, registers, maximum_status_reads),
            ),
        };
        progress.record(step_kind, taken)?;
    }
    Ok(progress.finish_bring_up())
}

/// **Take a device down by carrying out its teardown plan** in `domain`, through the caller's
/// window.
///
/// The walk takes each step in order, and writes every other bit of a word as it read it:
///
/// - [`TearDownStep::AssertReset`] reads the status word, sets the line's bit in the assert word by
///   a read and a write, then reads the status word at most `maximum_status_reads` times until the
///   line reads asserted (not [`is_deasserted`]). With a `maximum_status_reads` of zero it reads no
///   status after its write and reports the line not asserted.
/// - [`TearDownStep::DisableClock`] reads the clock's word, writes it with [`CLOCK_ENABLE`] clear and
///   reads it back. A word that still reads back with bit 31 set stops the walk.
///
/// It takes only a [`TearDownPlan`], so it never enables a clock or releases a reset, and its
/// [`TearDown::was_already_down`] speaks of the device. The bound is [`bring_up`]'s, and like it the
/// walk stops at the first failure and undoes nothing.
///
/// # Errors
///
/// A [`TearDownError`] naming the step that stopped the walk, whose error is one of:
///
/// - [`Error::ClockOutsideDomain`] or [`Error::ResetOutsideDomain`] for an identifier past
///   `domain`'s counts, before any access for that step;
/// - [`Error::ClockNotDisabled`] with the word read back, or [`Error::ResetNotAsserted`] with the last
///   status word read (with a `maximum_status_reads` of zero, the one read before the write).
///
/// # Examples
///
/// `examples/entropy_bring_up.rs` brings the TRNG up and takes it down again. [`TearDownPlan`]
/// shows that a bring-up plan given to `tear_down`, or a teardown plan given to `bring_up`, does
/// not compile.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "tear down")]
#[doc(alias = "gate")]
#[doc(alias = "assert")]
pub fn tear_down<D, R>(
    domain: &Domain<D>,
    plan: TearDownPlan<'_, D>,
    registers: &mut R,
    maximum_status_reads: u32,
) -> Result<TearDown, TearDownError>
where
    R: RegisterAccess<D> + ?Sized,
{
    let mut progress = Progress::new();
    walk_tear_down(&mut progress, domain, plan, registers, maximum_status_reads)?;
    Ok(progress.finish_tear_down())
}

/// Take each step of a teardown plan in `domain`, counting into `progress`.
fn walk_tear_down<D, R>(
    progress: &mut Progress,
    domain: &Domain<D>,
    plan: TearDownPlan<'_, D>,
    registers: &mut R,
    maximum_status_reads: u32,
) -> Result<(), TearDownError>
where
    R: RegisterAccess<D> + ?Sized,
{
    for &step in plan.steps() {
        progress
            .record_tear_down(take_tear_down_step(
                domain,
                step,
                registers,
                maximum_status_reads,
            ))
            .map_err(TearDownError::stopped)?;
    }
    Ok(())
}

/// **Take `gmac0` down by carrying out its teardown plan**, through the caller's SYS and always-on
/// windows.
///
/// [`Gmac0TearDown::always_on`] goes to the always-on window and then [`Gmac0TearDown::system`] to
/// the SYS window, each step taken as [`tear_down`] takes it. The step index counts across both
/// domains: steps 0 and 1 are the always-on resets, steps 2 to 4 the always-on clocks, and steps 5
/// to 7 the SYS clocks.
///
/// # Errors
///
/// As [`tear_down`]'s.
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[doc(alias = "gmac0")]
#[doc(alias = "tear down")]
pub fn tear_down_gmac0<R>(
    plan: &Gmac0TearDown,
    registers: &mut R,
    maximum_status_reads: u32,
) -> Result<TearDown, TearDownError>
where
    R: RegisterAccess<System> + RegisterAccess<AlwaysOn> + ?Sized,
{
    let mut progress = Progress::new();
    walk_tear_down(
        &mut progress,
        &ALWAYS_ON,
        plan.always_on(),
        registers,
        maximum_status_reads,
    )?;
    walk_tear_down(
        &mut progress,
        &SYSTEM,
        plan.system(),
        registers,
        maximum_status_reads,
    )?;
    Ok(progress.finish_tear_down())
}

/// **Bring a device up by carrying out what its node's `clocks` and `resets` name**, through the
/// caller's three windows.
///
/// Each item [`DeviceSpecifiers`] yields is one step, taken as [`bring_up`] takes it in its own
/// domain's window: the node's clocks in the order it lists them, then its resets. The walk acts
/// as it reads, as OpenBSD's `clock_enable_all` and `reset_deassert_all` do, so call
/// [`DeviceSpecifiers::validate`] first to refuse a malformed node before any access. A node names
/// what its tree names, not a known gate: the upstream `gmac0` node names a clock with no gate, so
/// bring `gmac0` up with [`bring_up_gmac0`].
///
/// # Errors
///
/// As [`bring_up`]'s, with [`Error::SpecifierNotAStep`] for a [`DeviceSpecifier::Other`], before
/// any access for that step, and each error the iterator yields, [`Error::Lookup`] among them.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{bring_up_specifiers, DeviceProperties, DeviceSpecifiers, RegisterAccess};
///
/// // One register file standing in for all three windows; the SYS resets release when written.
/// struct Memory(Vec<u32>);
/// impl<D> RegisterAccess<D> for Memory {
///     fn read(&mut self, offset: u32) -> u32 { self.0[offset as usize / 4] }
///     fn write(&mut self, offset: u32, value: u32) {
///         self.0[offset as usize / 4] = value;
///         if (0x2f8..0x308).contains(&offset) { self.0[offset as usize / 4 + 4] = !value; }
///     }
/// }
///
/// // The upstream tree's I2C5 node: clock 143 and reset 81 of `syscrg`, phandle 1.
/// let (clocks, resets) = ([0, 0, 0, 1, 0, 0, 0, 143], [0, 0, 0, 1, 0, 0, 0, 81]);
/// let node = DeviceProperties::new().with_clocks(&clocks).with_resets(&resets);
/// let syscrg = |_: u32, name: &[u8]| Ok::<_, ()>(Some(match name {
///     b"compatible" => &b"starfive,jh7110-syscrg\0"[..], _ => &[0, 0, 0, 1][..] }));
/// let done = bring_up_specifiers(DeviceSpecifiers::new(node, syscrg), &mut Memory(vec![0; 256]), 9);
/// assert_eq!(done.map(|done| done.steps_taken()), Ok(2));
/// ```
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
pub fn bring_up_specifiers<'a, 't, E, P, R>(
    specifiers: DeviceSpecifiers<'a, P>,
    registers: &mut R,
    maximum_status_reads: u32,
) -> Result<BringUp, BringUpError<E>>
where
    P: FnMut(u32, &[u8]) -> Result<Option<&'t [u8]>, E>,
    R: RegisterAccess<System> + RegisterAccess<SystemTopGroup> + RegisterAccess<AlwaysOn> + ?Sized,
{
    let mut progress = Progress::new();
    for specifier in specifiers {
        match specifier {
            Err(cause) => return Err(progress.stop_without_step(cause)),
            Ok(DeviceSpecifier::System(step)) => progress.record(
                kind(&step),
                take_step(&SYSTEM, step, registers, maximum_status_reads),
            )?,
            Ok(DeviceSpecifier::SystemTopGroup(step)) => progress.record(
                kind(&step),
                take_step(&SYSTEM_TOP_GROUP, step, registers, maximum_status_reads),
            )?,
            Ok(DeviceSpecifier::AlwaysOn(step)) => progress.record(
                kind(&step),
                take_step(&ALWAYS_ON, step, registers, maximum_status_reads),
            )?,
            Ok(DeviceSpecifier::Other { pointer_handle, .. }) => {
                return Err(progress.stop_without_step(Error::SpecifierNotAStep { pointer_handle }));
            }
        }
    }
    Ok(progress.finish_bring_up())
}

/// **The pulse-width-modulation audio converter's bring-up**, SYS domain: its bus clock (clock 157,
/// `JH7110_SYSCLK_PWMDAC_APB`), its core clock (158, `JH7110_SYSCLK_PWMDAC_CORE`), then its reset
/// (reset 96, `JH7110_SYSRST_PWMDAC_APB`). The clocks and reset Linux's `jh7110.dtsi` gives the
/// `pwmdac` node, numbered as its binding headers number them.
///
/// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
#[doc(alias = "pwmdac")]
pub const PULSE_WIDTH_MODULATION_DIGITAL_TO_ANALOG_CONVERTER_BRING_UP: Plan<'static, System> =
    Plan::new(&[
        Step::EnableClock(ClockId::new(157)),
        Step::EnableClock(ClockId::new(158)),
        Step::DeassertReset(ResetId::new(96)),
    ]);

/// **The DMA engine's bring-up**, STG domain: its two bus clocks (clocks 27 and 28,
/// `JH7110_STGCLK_DMA1P_AXI` and `JH7110_STGCLK_DMA1P_AHB`), then its two resets (5 and 6,
/// `JH7110_STGRST_DMA1P_AXI` and `JH7110_STGRST_DMA1P_AHB`). The clocks and resets Linux's
/// `jh7110.dtsi` gives the `dma-controller@16050000` node, numbered as its binding headers number
/// them.
///
/// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
#[doc(alias = "dma")]
pub const AUDIO_DIRECT_MEMORY_ACCESS_BRING_UP: Plan<'static, SystemTopGroup> = Plan::new(&[
    Step::EnableClock(ClockId::new(27)),
    Step::EnableClock(ClockId::new(28)),
    Step::DeassertReset(ResetId::new(5)),
    Step::DeassertReset(ResetId::new(6)),
]);

/// **One share of a device's bring-up**: a plan and the domain it is of, or an Ethernet port's
/// steps, which cross domains or need the caller's transmit parent. The domain is part of each
/// plan's type, so a plan cannot be put in another domain's variant; which window a variant means
/// is this type's own table.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{Device, Part};
///
/// let trng = Device::at(0x1600_c000).expect("the TRNG is in the table");
/// assert!(matches!(trng.parts, [Part::SystemTopGroup(_)]));
/// ```
///
/// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Part {
    /// Steps run against the STG window, in the order the silicon needs.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    SystemTopGroup(Plan<'static, SystemTopGroup>),
    /// Steps run against the SYS window, in the order the silicon needs.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    System(Plan<'static, System>),
    /// Steps run against the always-on window, in the order the silicon needs.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    AlwaysOn(Plan<'static, AlwaysOn>),
    /// The first gigabit Ethernet controller's steps, against the SYS and always-on windows.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    Gmac0EthernetPort(Gmac0BringUp),
    /// The second gigabit Ethernet controller's steps, against the SYS window.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    Gmac1EthernetPort(Gmac1BringUp),
}

impl Part {
    /// The `index`th step of this part.
    fn step(&self, index: usize) -> Option<AnyStep> {
        match self {
            Part::SystemTopGroup(plan) => plan
                .steps()
                .get(index)
                .copied()
                .map(AnyStep::SystemTopGroup),
            Part::System(plan) => plan.steps().get(index).copied().map(AnyStep::System),
            Part::AlwaysOn(plan) => plan.steps().get(index).copied().map(AnyStep::AlwaysOn),
            Part::Gmac0EthernetPort(bring_up) => bring_up.step(index).map(|step| match step {
                Gmac0Step::System(step) => AnyStep::System(step),
                Gmac0Step::AlwaysOn(step) => AnyStep::AlwaysOn(step),
            }),
            Part::Gmac1EthernetPort(bring_up) => bring_up.step(index).map(AnyStep::System),
        }
    }

    /// The `index`th step of this part with the caller's transmit parent applied to an Ethernet
    /// part.
    fn step_with_parents(&self, index: usize, parents: EthernetTransmitParents) -> Option<AnyStep> {
        match self {
            Part::Gmac0EthernetPort(bring_up) => {
                let plan = match parents.gmac0 {
                    Some(parent) => bring_up.with_transmit_parent(parent),
                    None => *bring_up,
                };
                plan.step(index).map(|step| match step {
                    Gmac0Step::System(step) => AnyStep::System(step),
                    Gmac0Step::AlwaysOn(step) => AnyStep::AlwaysOn(step),
                })
            }
            Part::Gmac1EthernetPort(bring_up) => {
                let plan = match parents.gmac1 {
                    Some(parent) => bring_up.with_transmit_parent(parent),
                    None => *bring_up,
                };
                plan.step(index).map(AnyStep::System)
            }
            _ => self.step(index),
        }
    }
}

/// The steps of a device's parts in order, walked by two indices rather than by an iterator chain,
/// so that Kani unrolls a bounded loop instead of nested closures.
struct Steps<'a> {
    parts: &'a [Part],
    part: usize,
    step: usize,
}

impl Iterator for Steps<'_> {
    type Item = AnyStep;

    fn next(&mut self) -> Option<AnyStep> {
        while self.part < self.parts.len() {
            if let Some(step) = self.parts[self.part].step(self.step) {
                self.step += 1;
                return Some(step);
            }
            self.part += 1;
            self.step = 0;
        }
        None
    }
}

/// **One step and the domain it is of**, so steps of different domains can be walked as one list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AnyStep {
    SystemTopGroup(Step<SystemTopGroup>),
    System(Step<System>),
    AlwaysOn(Step<AlwaysOn>),
}

impl AnyStep {
    fn window(&self) -> WindowName {
        match self {
            AnyStep::SystemTopGroup(_) => WindowName::SystemTopGroup,
            AnyStep::System(_) => WindowName::System,
            AnyStep::AlwaysOn(_) => WindowName::AlwaysOn,
        }
    }

    fn kind(&self) -> Kind {
        match self {
            AnyStep::SystemTopGroup(step) => kind(step),
            AnyStep::System(step) => kind(step),
            AnyStep::AlwaysOn(step) => kind(step),
        }
    }

    /// The byte offset of the clock word an `EnableClock` step names, or `None`.
    fn clock_offset(&self) -> Option<u32> {
        fn offset<D>(domain: &Domain<D>, step: &Step<D>) -> Option<u32> {
            match *step {
                Step::EnableClock(clock) => domain.clock_offset(clock),
                _ => None,
            }
        }
        match self {
            AnyStep::SystemTopGroup(step) => offset(&SYSTEM_TOP_GROUP, step),
            AnyStep::System(step) => offset(&SYSTEM, step),
            AnyStep::AlwaysOn(step) => offset(&ALWAYS_ON, step),
        }
    }

    /// The status word and mask of the reset a `DeassertReset` step names, or `None`.
    fn reset_status(&self) -> Option<(u32, u32)> {
        fn status<D>(domain: &Domain<D>, step: &Step<D>) -> Option<(u32, u32)> {
            match *step {
                Step::DeassertReset(reset) => domain
                    .reset_bit(reset)
                    .map(|bit| (bit.status_offset, bit.mask)),
                _ => None,
            }
        }
        match self {
            AnyStep::SystemTopGroup(step) => status(&SYSTEM_TOP_GROUP, step),
            AnyStep::System(step) => status(&SYSTEM, step),
            AnyStep::AlwaysOn(step) => status(&ALWAYS_ON, step),
        }
    }

    /// **Take this one step through the crate's own `take_step`**, in its domain's window.
    fn take(
        self,
        registers: &mut impl Registers,
        maximum_status_reads: u32,
    ) -> Result<bool, Error> {
        match self {
            AnyStep::SystemTopGroup(step) => {
                take_step(&SYSTEM_TOP_GROUP, step, registers, maximum_status_reads)
            }
            AnyStep::System(step) => take_step(&SYSTEM, step, registers, maximum_status_reads),
            AnyStep::AlwaysOn(step) => take_step(&ALWAYS_ON, step, registers, maximum_status_reads),
        }
    }
}

/// **A block of the chip that a caller brings up**, keyed by the physical address its registers
/// start at.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::Device;
///
/// let trng = Device::at(0x1600_c000).expect("the TRNG is in the table");
/// assert_eq!(trng.base_physical_address, 0x1600_c000);
/// ```
///
/// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Device {
    /// The device tree's `reg` base for the block.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    pub base_physical_address: u64,
    /// What it needs, domain by domain.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    pub parts: &'static [Part],
    /// The one clock a client may set the rate of, a SYS clock, or `None`.
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    pub rated_clock: Option<ClockId<System>>,
}

/// **Each Ethernet port's transmit parent, as the caller's board states it.** The crate has no
/// built-in parent: [`EthernetTransmitParents::default`] states neither, and
/// [`Device::bring_up`] refuses an Ethernet port whose parent is not stated with
/// [`Error::NoTransmitParent`]. The caller reads each port's parent from its device tree.
///
/// # Examples
///
/// ```
/// use jh7110_clock_and_reset::{EthernetTransmitParents, TransmitParent, Gmac1TransmitParent};
///
/// let parents = EthernetTransmitParents::default()
///     .with_gmac0_transmit_parent(TransmitParent::ReducedMediaIndependentInterfaceRtx)
///     .with_gmac1_transmit_parent(Gmac1TransmitParent::ReducedMediaIndependentInterfaceRtx);
/// let _ = parents;
/// ```
///
/// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct EthernetTransmitParents {
    gmac0: Option<TransmitParent>,
    gmac1: Option<Gmac1TransmitParent>,
}

impl EthernetTransmitParents {
    /// **These parents with `gmac0`'s transmit parent stated.**
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{EthernetTransmitParents, TransmitParent};
    ///
    /// let parents = EthernetTransmitParents::default()
    ///     .with_gmac0_transmit_parent(TransmitParent::ReducedMediaIndependentInterfaceRtx);
    /// let _ = parents;
    /// ```
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    #[must_use]
    pub const fn with_gmac0_transmit_parent(mut self, parent: TransmitParent) -> Self {
        self.gmac0 = Some(parent);
        self
    }

    /// **These parents with `gmac1`'s transmit parent stated.**
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{EthernetTransmitParents, Gmac1TransmitParent};
    ///
    /// let parents = EthernetTransmitParents::default()
    ///     .with_gmac1_transmit_parent(Gmac1TransmitParent::GigabitTransmitSource);
    /// let _ = parents;
    /// ```
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    #[must_use]
    pub const fn with_gmac1_transmit_parent(mut self, parent: Gmac1TransmitParent) -> Self {
        self.gmac1 = Some(parent);
        self
    }
}

/// **Every device a caller serves.** The TRNG and both GMAC ports, both SD/MMC controllers, I2C5
/// (the bus to the PMIC), the pulse-width-modulation audio converter and the DMA engine that feeds
/// it. The bases are the published trees' `reg`, which both agree on. No Ethernet row carries a
/// transmit parent: the caller states each through [`EthernetTransmitParents`].
///
/// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
pub const DEVICES: &[Device] = &[
    Device {
        base_physical_address: 0x1600_c000,
        parts: &[Part::SystemTopGroup(ENTROPY_BRING_UP)],
        rated_clock: None,
    },
    Device {
        base_physical_address: 0x1603_0000,
        parts: &[Part::Gmac0EthernetPort(GMAC0_BRING_UP)],
        rated_clock: None,
    },
    Device {
        base_physical_address: 0x1604_0000,
        parts: &[Part::Gmac1EthernetPort(GMAC1_BRING_UP)],
        rated_clock: None,
    },
    Device {
        base_physical_address: 0x1601_0000,
        parts: &[Part::System(SD_IO_BRING_UP[0])],
        rated_clock: Some(SYSTEM_CLOCK_SD_CARD[0]),
    },
    Device {
        base_physical_address: 0x1602_0000,
        parts: &[Part::System(SD_IO_BRING_UP[1])],
        rated_clock: Some(SYSTEM_CLOCK_SD_CARD[1]),
    },
    Device {
        base_physical_address: 0x1205_0000,
        parts: &[Part::System(POWER_MANAGEMENT_CHIP_BUS_BRING_UP)],
        rated_clock: None,
    },
    Device {
        base_physical_address: 0x100b_0000,
        parts: &[Part::System(
            PULSE_WIDTH_MODULATION_DIGITAL_TO_ANALOG_CONVERTER_BRING_UP,
        )],
        rated_clock: None,
    },
    Device {
        base_physical_address: 0x1605_0000,
        parts: &[Part::SystemTopGroup(AUDIO_DIRECT_MEMORY_ACCESS_BRING_UP)],
        rated_clock: None,
    },
];

impl Device {
    /// **The device whose registers start at `base_physical_address`**, or `None`, which an address
    /// of 0 always is.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::Device;
    ///
    /// assert!(Device::at(0x1600_c000).is_some());
    /// assert!(Device::at(0).is_none());
    /// ```
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    #[must_use]
    pub fn at(base_physical_address: u64) -> Option<&'static Device> {
        DEVICES
            .iter()
            .find(|d| d.base_physical_address == base_physical_address)
    }

    /// Whether `registers` holds every window this device's plan draws on. [`Device::set_rate`]
    /// also needs the SYS window and the syscon, and checks for them itself.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{Device, Registers, WindowName};
    ///
    /// struct NoneHeld;
    /// impl Registers for NoneHeld {
    ///     fn is_held(&self, _window: WindowName) -> bool { false }
    ///     fn read(&mut self, _window: WindowName, _offset: u32) -> u32 { 0 }
    ///     fn write(&mut self, _window: WindowName, _offset: u32, _value: u32) {}
    /// }
    /// let trng = Device::at(0x1600_c000).expect("the TRNG is in the table");
    /// assert!(!trng.is_served_by(&NoneHeld));
    /// ```
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    pub fn is_served_by(&self, registers: &impl Registers) -> bool {
        self.steps().all(|step| registers.is_held(step.window()))
    }

    /// The `index`th clock the plan enables, counted across the parts in order: its window and its
    /// domain's clock number.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{Device, WindowName};
    ///
    /// let trng = Device::at(0x1600_c000).expect("the TRNG is in the table");
    /// assert_eq!(trng.clock(0), Some((WindowName::SystemTopGroup, 15)));
    /// assert!(trng.clock(usize::MAX).is_none());
    /// ```
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    #[must_use]
    pub fn clock(&self, index: usize) -> Option<(WindowName, u32)> {
        let step = self.nth_step(index, |kind| matches!(kind, Kind::EnableClock(_)))?;
        match step.kind() {
            Kind::EnableClock(clock) => Some((step.window(), clock)),
            _ => None,
        }
    }

    /// The `index`th reset the plan releases, counted as [`Device::clock`] counts.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{Device, WindowName};
    ///
    /// let trng = Device::at(0x1600_c000).expect("the TRNG is in the table");
    /// assert_eq!(trng.reset(0), Some((WindowName::SystemTopGroup, 3)));
    /// assert!(trng.reset(usize::MAX).is_none());
    /// ```
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    #[must_use]
    pub fn reset(&self, index: usize) -> Option<(WindowName, u32)> {
        let step = self.nth_step(index, |kind| matches!(kind, Kind::DeassertReset(_)))?;
        match step.kind() {
            Kind::DeassertReset(reset) => Some((step.window(), reset)),
            _ => None,
        }
    }

    /// The `index`th step, counted across the parts in order, among those whose kind `wanted`
    /// accepts. Two plain loops, so Kani unrolls a bounded count instead of an iterator chain.
    fn nth_step(&self, index: usize, wanted: fn(Kind) -> bool) -> Option<AnyStep> {
        let mut seen = 0usize;
        let mut part = 0;
        while part < self.parts.len() {
            let mut at = 0;
            while let Some(step) = self.parts[part].step(at) {
                if wanted(step.kind()) {
                    if seen == index {
                        return Some(step);
                    }
                    seen += 1;
                }
                at += 1;
            }
            part += 1;
        }
        None
    }

    /// Every step of every part, in plan order.
    fn steps(&self) -> Steps<'_> {
        Steps {
            parts: self.parts,
            part: 0,
            step: 0,
        }
    }

    /// The index the missing transmit parent step of an Ethernet part takes, or `None` when every
    /// Ethernet part has its parent stated.
    ///
    /// The constants 3 and 2 count steps within the Ethernet part, so they are device step indexes
    /// only when that part comes first; every row of [`DEVICES`] with an Ethernet part puts it
    /// first.
    fn missing_transmit_parent_step(&self, parents: EthernetTransmitParents) -> Option<usize> {
        for part in self.parts {
            match part {
                Part::Gmac0EthernetPort(_) if parents.gmac0.is_none() => return Some(3),
                Part::Gmac1EthernetPort(_) if parents.gmac1.is_none() => return Some(2),
                _ => {}
            }
        }
        None
    }

    /// **Bring the device up**: every clock step and parent choice of every part first, in plan
    /// order, then every reset. Each step goes through the crate's own `take_step` engine, one
    /// step at a time; a step that fails is counted and the walk goes on to the next. Idempotent.
    /// A reset is polled at most `maximum_status_reads` times: a `maximum_status_reads` of zero
    /// reads no status after the reset write and reports the reset not deasserted. The caller has
    /// checked [`Device::is_served_by`].
    ///
    /// Each Ethernet port's transmit parent comes from `transmit_parents`; the crate has no
    /// built-in parent and refuses a port whose parent is not stated with
    /// [`Error::NoTransmitParent`], before any access, with [`Counts::default`] and the missing
    /// parent step's index (3 for gmac0, 2 for gmac1).
    ///
    /// Returns `Ok(counts)` when every step ran without failure. The walk does not read a selected
    /// parent back, so `Ok` does not vouch for one.
    ///
    /// # Errors
    ///
    /// A [`BringUpError`] naming the first step that failed, its index in the device's parts in
    /// order, and the finished [`Counts`] of the whole walk.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{Device, EthernetTransmitParents, Registers, WindowName};
    ///
    /// struct Zero;
    /// impl Registers for Zero {
    ///     fn is_held(&self, _window: WindowName) -> bool { true }
    ///     fn read(&mut self, _window: WindowName, _offset: u32) -> u32 { 0 }
    ///     fn write(&mut self, _window: WindowName, _offset: u32, _value: u32) {}
    /// }
    /// let trng = Device::at(0x1600_c000).expect("the TRNG is in the table");
    /// let refused = trng
    ///     .bring_up(&mut Zero, 4, EthernetTransmitParents::default())
    ///     .expect_err("no clock runs");
    /// assert_eq!(refused.counts().clocks_in_plan, 2);
    /// ```
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    pub fn bring_up(
        &self,
        registers: &mut impl Registers,
        maximum_status_reads: u32,
        transmit_parents: EthernetTransmitParents,
    ) -> Result<Counts, BringUpError> {
        if let Some(step_index) = self.missing_transmit_parent_step(transmit_parents) {
            return Err(BringUpError::new(
                step_index,
                Error::NoTransmitParent,
                Counts::default(),
            ));
        }
        let mut counts = Counts::default();
        let mut up_before = true;
        let mut first_failure: Option<(usize, Error)> = None;
        // Clocks before resets across the whole device, not part by part: a reset in one domain
        // may need a clock in another, and Linux's reset driver warns that a deassert against a
        // gated clock can hang.
        for pass in [0, 1] {
            let mut index = 0;
            for part in self.parts {
                let mut at = 0;
                while let Some(step) = part.step_with_parents(at, transmit_parents) {
                    let step_kind = step.kind();
                    let is_reset = matches!(step_kind, Kind::DeassertReset(_));
                    if (pass == 0 && !is_reset) || (pass == 1 && is_reset) {
                        let taken = step.take(&mut *registers, maximum_status_reads);
                        counts.count(step_kind, &taken, &mut up_before);
                        if let Err(error) = taken
                            && first_failure.is_none()
                        {
                            first_failure = Some((index, error));
                        }
                    }
                    at += 1;
                    index += 1;
                }
            }
        }
        counts.already_up = up_before && counts.clocks_in_plan + counts.resets_in_plan > 0;
        match first_failure {
            Some((step_index, error)) => Err(BringUpError::new(step_index, error, counts)),
            None => Ok(counts),
        }
    }

    /// **The `index`th clock's raw word**, read from the window that holds it.
    ///
    /// The caller has checked [`Device::is_served_by`].
    ///
    /// # Errors
    ///
    /// [`Error::IndexOutOfRange`] when `index` is at or past the device's own clocks, and
    /// [`Error::ClockOutsideDomain`] when the clock identifier its plan names is past its domain's
    /// clocks; neither reads the window.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{Device, Registers, WindowName};
    ///
    /// struct Zero;
    /// impl Registers for Zero {
    ///     fn is_held(&self, _window: WindowName) -> bool { true }
    ///     fn read(&mut self, _window: WindowName, _offset: u32) -> u32 { 0 }
    ///     fn write(&mut self, _window: WindowName, _offset: u32, _value: u32) {}
    /// }
    /// let trng = Device::at(0x1600_c000).expect("the TRNG is in the table");
    /// assert_eq!(trng.read_clock(&mut Zero, 0), Ok(0));
    /// assert!(matches!(
    ///     trng.read_clock(&mut Zero, usize::MAX),
    ///     Err(jh7110_clock_and_reset::Error::IndexOutOfRange { .. })
    /// ));
    /// ```
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    pub fn read_clock(&self, registers: &mut impl Registers, index: usize) -> Result<u32, Error> {
        let step = self
            .nth_step(index, |kind| matches!(kind, Kind::EnableClock(_)))
            .ok_or(Error::IndexOutOfRange { index })?;
        let Kind::EnableClock(clock) = step.kind() else {
            // `nth_step` answers only a step its predicate accepted.
            return Err(Error::IndexOutOfRange { index });
        };
        let offset = step
            .clock_offset()
            .ok_or(Error::ClockOutsideDomain { clock })?;
        Ok(registers.read(step.window(), offset))
    }

    /// **Whether the `index`th reset is released**, read from its own status bit alone. The other
    /// 31 lines of the status word belong to other devices, so nothing of them leaves this
    /// function.
    ///
    /// The caller has checked [`Device::is_served_by`].
    ///
    /// # Errors
    ///
    /// [`Error::IndexOutOfRange`] when `index` is at or past the device's own resets, and
    /// [`Error::ResetOutsideDomain`] when the reset identifier its plan names is past its domain's
    /// resets; neither reads the window.
    ///
    /// # Examples
    ///
    /// ```
    /// use jh7110_clock_and_reset::{Device, Registers, WindowName};
    ///
    /// struct Zero;
    /// impl Registers for Zero {
    ///     fn is_held(&self, _window: WindowName) -> bool { true }
    ///     fn read(&mut self, _window: WindowName, _offset: u32) -> u32 { 0 }
    ///     fn write(&mut self, _window: WindowName, _offset: u32, _value: u32) {}
    /// }
    /// let trng = Device::at(0x1600_c000).expect("the TRNG is in the table");
    /// assert_eq!(trng.read_reset(&mut Zero, 0), Ok(false));
    /// ```
    ///
    /// Name: ratified 2026-12-26 (calef, `jh7110_clock_and_reset#71`).
    pub fn read_reset(&self, registers: &mut impl Registers, index: usize) -> Result<bool, Error> {
        let step = self
            .nth_step(index, |kind| matches!(kind, Kind::DeassertReset(_)))
            .ok_or(Error::IndexOutOfRange { index })?;
        let Kind::DeassertReset(reset) = step.kind() else {
            // `nth_step` answers only a step its predicate accepted.
            return Err(Error::IndexOutOfRange { index });
        };
        let (status_offset, mask) = step
            .reset_status()
            .ok_or(Error::ResetOutsideDomain { reset })?;
        Ok(is_deasserted(
            registers.read(step.window(), status_offset),
            mask,
        ))
    }
}

/// Each example fails to compile outside the crate, because its type is `#[non_exhaustive]`.
///
/// ```compile_fail,E0004
/// fn all(window: jh7110_clock_and_reset::WindowName) {
///     use jh7110_clock_and_reset::WindowName::*;
///     match window {
///         SystemTopGroup | System | AlwaysOn | SystemController => {}
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// fn all(part: jh7110_clock_and_reset::Part) {
///     use jh7110_clock_and_reset::Part::*;
///     match part {
///         SystemTopGroup(_) | System(_) | AlwaysOn(_) | Gmac0EthernetPort(_) | Gmac1EthernetPort(_) => {}
///     }
/// }
/// ```
///
/// ```compile_fail,E0639
/// let _ = jh7110_clock_and_reset::Device {
///     base_physical_address: 0,
///     parts: &[],
///     rated_clock: None,
/// };
/// ```
///
/// ```compile_fail,E0639
/// let _ = jh7110_clock_and_reset::Counts {
///     clocks_in_plan: 0,
///     clocks_running: 0,
///     resets_in_plan: 0,
///     resets_released: 0,
///     steps_refused: 0,
///     already_up: false,
/// };
/// ```
#[cfg(doctest)]
struct NonExhaustiveExamples;
