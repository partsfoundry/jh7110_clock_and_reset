# Changelog

Dates are UTC. One line per release, what changed and why, so a reader of the diff has the
sentence beside it.

## Unreleased

- Added: `clock_hertz` computes any clock's rate from the words a caller reads, back to the
  oscillator, the phase-locked loops (PLLs) and the board clocks the caller supplies.
  `SYSTEM_CLOCK_TREE`, `SYSTEM_TOP_GROUP_CLOCK_TREE` and `ALWAYS_ON_CLOCK_TREE` give every clock's
  parents, multiplexer width and divider width.
- `advanced_extensible_interface_configuration_0_hertz` and
  `inter_integrated_circuit_5_clock_hertz` now go through `clock_hertz`, with their values
  unchanged. Kani proves the computation total and a zero divider field dividing by one, each with
  a falsification patch.

## 0.1.0 (2026-12-10)

- First version. The register offsets, bit fields and bring-up plans of the JH7110's clock and
  reset generator in its STG (System-Top-Group), SYS (system) and always-on domains. Each carries its
  domain as a type parameter, so a clock or reset of one domain handed to another does not compile. `bring_up`
  walks a plan through a caller's register access, and `DeviceSpecifiers` reads either of the
  chip's two device trees' clock and reset specifiers into those steps. Kani harnesses prove its
  claims, and each carries a patch that makes it fail.

## BUGS

- The template's lag check guards the CI pin, not this file; a change that matters to a user of
  the crate belongs in a release line here.
