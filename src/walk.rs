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
/// needs from the caller. `D` is the domain's marker type, so a walk of an STG plan reaches only
/// the STG window; a caller with all three windows implements it three times on one type.
///
/// On a board, `read` and `write` are volatile 32-bit accesses at the window's base plus `offset`;
/// in a test, a register file in memory (`examples/entropy_bring_up.rs`). `read` takes `&mut self`
/// because a read of a device register is an access to the device. Neither can fail: a mapped
/// window always answers. The shape is `jh7110_entropy`'s `sequence::RegisterAccess`, and NetBSD
/// reaches the same words by offset with `bus_space_read_4` and `bus_space_write_4`.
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

/// **Why a bring-up stopped, and at which step.** The steps before [`step_index`](Self::step_index) were taken and
/// left as they are; the walk undoes nothing. The step it names may have written its word: a
/// clock that did not read enabled, or a reset that did not read released.
///
/// `E` is the error of the caller's phandle lookup, for the walk of a node's specifiers; the
/// other walks answer `BringUpError<Infallible>`, the default, written `BringUpError`. A teardown
/// answers a [`TearDownError`] instead, so an error of one direction does not pass for the other.
///
/// Every refusal of a walk has a step, so the step sits beside the error and not inside each
/// variant of [`Error`].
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
/// let refused = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut Stuck([0; 64]), 1000)
///     .expect_err("the status word never sets bit 3");
/// assert_eq!(refused.step_index(), 2);
/// assert!(matches!(refused.error(), Error::ResetNotDeasserted { status_word: 0, .. }));
/// ```
///
/// Name: ratified 2026-12-16 (calef, `jh7110_clock_and_reset#61`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BringUpError<E = Infallible> {
    step_index: usize,
    error: Error<E>,
}

impl<E> BringUpError<E> {
    /// The error of a bring-up that `stopped` at a step.
    fn stopped((step_index, error): (usize, Error<E>)) -> Self {
        BringUpError { step_index, error }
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

impl<E: core::fmt::Display> core::fmt::Display for BringUpError<E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "the bring-up stopped at step {}: {}",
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
fn take_step<D, R, E>(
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

/// What a walk has done so far: the steps taken, and whether each read in its target state
/// before the walk wrote it.
struct Progress {
    steps_taken: usize,
    target_state_held: bool,
}

impl Progress {
    const fn new() -> Self {
        Progress {
            steps_taken: 0,
            target_state_held: true,
        }
    }

    /// Count a step the walk took, or answer its index with the error that stopped the walk.
    fn record<E>(&mut self, taken: Result<bool, Error<E>>) -> Result<(), (usize, Error<E>)> {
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
/// The walk takes each step in order, and writes every other bit of a word as it read it:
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
        progress
            .record(take_step(domain, step, registers, maximum_status_reads))
            .map_err(BringUpError::stopped)?;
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
        let taken = match step {
            Gmac0Step::System(step) => take_step(&SYSTEM, step, registers, maximum_status_reads),
            Gmac0Step::AlwaysOn(step) => {
                take_step(&ALWAYS_ON, step, registers, maximum_status_reads)
            }
        };
        progress.record(taken).map_err(BringUpError::stopped)?;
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
            .record(take_tear_down_step(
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
        let taken = match specifier {
            Err(cause) => Err(cause),
            Ok(DeviceSpecifier::System(step)) => {
                take_step(&SYSTEM, step, registers, maximum_status_reads)
            }
            Ok(DeviceSpecifier::SystemTopGroup(step)) => {
                take_step(&SYSTEM_TOP_GROUP, step, registers, maximum_status_reads)
            }
            Ok(DeviceSpecifier::AlwaysOn(step)) => {
                take_step(&ALWAYS_ON, step, registers, maximum_status_reads)
            }
            Ok(DeviceSpecifier::Other { pointer_handle, .. }) => {
                Err(Error::SpecifierNotAStep { pointer_handle })
            }
        };
        progress.record(taken).map_err(BringUpError::stopped)?;
    }
    Ok(progress.finish_bring_up())
}
