# Changelog

Dates are UTC. One line per release, what changed and why, so a reader of the diff has the
sentence beside it.

## Unreleased

- Added: a caller can turn a device back off. A `TearDownPlan` holds `TearDownStep`s of two kinds.
  `GateClock` clears bit 31 and reads the word back. `AssertReset` sets the reset bit and waits for
  the status word to read asserted, within the same bound as a release. `tear_down` walks a
  teardown plan in one domain. `tear_down_gmac0` walks the Ethernet controller's across both. Each
  answers `TearDown`: the steps taken, and whether the device was already down.
- `Step` and `Plan` are unchanged, so the walk's direction is in the plan's type. A bring-up plan
  handed to `tear_down` does not compile, and neither does a teardown plan handed to `bring_up`.
- Added: a teardown plan for each device, the reverse of its bring-up, so that it asserts every
  reset before it gates a clock. They are `ENTROPY_TEAR_DOWN`,
  `POWER_MANAGEMENT_CHIP_BUS_TEAR_DOWN`, `SD_IO_TEAR_DOWN`, `PCI_EXPRESS_SYSTEM_TOP_GROUP_TEAR_DOWN`
  and `GMAC0_TEAR_DOWN`. The last is a `Gmac0TearDown`, with an always-on half and a system half.
- No plan reverses `PCI_EXPRESS_SYSTEM_BRING_UP`. Its clock and reset are the bus into the whole
  System-Top-Group domain. Every device there shares it, and so do this crate's own words there.
- `ENTROPY_TEAR_DOWN` asserts a reset and gates two clocks that the crypto engine and its direct
  memory access (DMA) engine share, and says so.
- Added: `Error::ClockNotGated` and `Error::ResetNotAsserted`, the two refusals a teardown names. They
  are new variants of a `#[non_exhaustive]` enum, so a match with a wildcard arm needs no change.
- Added: six Kani harnesses with falsification patches. They cover every fixed teardown's order and
  the Ethernet controller's. They cover the walk's asserts before its first gate, and an assert's
  bound on status reads. They cover the writes after a refusal, and the bits each write changes.
- Host tests walk each bring-up plan and then its teardown. They cover a reset that never asserts,
  a gate that drops its write, and an identifier outside its domain. Two doctests check that a plan
  of the wrong direction does not compile.
- Provisional, as the names round leaves them: `TearDownStep` with `GateClock` and `AssertReset`,
  and `TearDownPlan`. Also `tear_down`, `tear_down_gmac0`, and `TearDown` with `steps_taken` and
  `was_already_down`. Also `Gmac0TearDown` with `always_on` and `system`, and every `*_TEAR_DOWN`
  constant. Also `Error::ClockNotGated` and `Error::ResetNotAsserted`.
- The teardown walks answer `BringUpError`. Its name goes to the names round as a question of its
  own.

## 0.1.0 (2026-12-10)

- First version. The register offsets, bit fields and bring-up plans of the JH7110's clock and
  reset generator in its STG (System-Top-Group), SYS (system) and always-on domains. Each carries
  its domain in its type, so a clock or reset of one domain handed to another does not compile. `bring_up`
  walks a plan through a caller's register access, and `DeviceSpecifiers` reads either of the
  chip's two device trees' clock and reset specifiers into those steps. Kani harnesses prove its
  claims, and each carries a patch that makes it fail.

## BUGS

- The template's lag check guards the CI pin, not this file; a change that matters to a user of
  the crate belongs in a release line here.
