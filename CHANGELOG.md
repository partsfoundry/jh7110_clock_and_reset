# Changelog

Dates are UTC. One line per release, what changed and why, so a reader of the diff has the
sentence beside it.

## Unreleased

- Added: `clock_hertz` computes any clock's rate from the words a caller reads, back to the
  oscillator, the phase-locked loops (PLLs) and the board clocks the caller supplies. It answers a
  `Result` and never a rate of zero. `RateError` names a clock in no table, a missing word, a
  multiplexer value with no input, a divider field that reads zero and a root left at zero. It
  also names a chain longer than the bound, and a divider whose format the sources disagree on
  (`uart3_core`, `uart4_core` and `uart5_core`). It reads the whole 6-bit multiplexer and 24-bit
  divider fields. `ClockWords::new()` starts empty and `with_system`, `with_system_top_group` and
  `with_always_on` add each domain's words. Kani proves the computation total and a zero divider
  refused, each with a falsification patch.
- `one_based_divider`, `advanced_extensible_interface_configuration_0_hertz` and
  `inter_integrated_circuit_5_clock_hertz` keep their 0.1.0 answers: they read a zero divider as
  one, and the two rate functions keep their 2-, 2- and 4-bit field widths.
- Provisional names, until a names round: `clock_hertz`, `RateClock` and its variants and
  constructors, `BoardClock` and its variants, `BoardClock::COUNT`, `ClockSourceRates`, its
  fields and `ClockSourceRates::new`. Also `ClockWords`, `ClockWords::new`, `with_system`, `with_system_top_group`,
  `with_always_on`, `ClockWords::word`, `RateError` and its variants `UnknownClock`,
  `WordNotSupplied`, `NoSuchInput`, `ZeroDivider`, `DividerFormatUnsettled`, `RateNotSupplied`
  and `ChainTooLong`.

## 0.1.0 (2026-12-10)

- First version. The register offsets, bit fields and bring-up plans of the JH7110's clock and
  reset generator in its STG (System-Top-Group), SYS (system) and always-on domains. Each is typed
  by its domain, so a clock or reset of one domain handed to another does not compile. `bring_up`
  walks a plan through a caller's register access, and `DeviceSpecifiers` reads either of the
  chip's two device trees' clock and reset specifiers into those steps. Kani harnesses prove its
  claims, and each carries a patch that makes it fail.

## BUGS

- The template's lag check guards the CI pin, not this file; a change that matters to a user of
  the crate belongs in a release line here.
