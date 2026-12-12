# Changelog

Dates are UTC. One line per release, what changed and why, so a reader of the diff has the
sentence beside it.

## Unreleased

- Added: a caller can turn a device back off. `Step` gains `GateClock`, which clears bit 31 and reads
  the word back, and `AssertReset`, which sets the reset bit and waits for the status word to read
  asserted within the same bound as a release. `tear_down` walks a teardown plan in one domain and
  `tear_down_gmac0` walks the Ethernet controller's across both, each answering `TearDown` with the
  steps taken and whether the device was already down.
- Added: a teardown plan for every fixed bring-up plan, each reversing its steps so that it asserts
  every reset before it gates its clocks: `ENTROPY_TEAR_DOWN`,
  `POWER_MANAGEMENT_CHIP_BUS_TEAR_DOWN`, `SD_IO_TEAR_DOWN`, `PCI_EXPRESS_SYSTEM_TOP_GROUP_TEAR_DOWN`
  and `GMAC0_TEAR_DOWN` (with `Gmac0TearDown`). No plan reverses `PCI_EXPRESS_SYSTEM_BRING_UP`. Its
  clock and reset are the bus into the whole System-Top-Group domain, which every device there
  shares.
  `ENTROPY_TEAR_DOWN` asserts a reset shared with the crypto engine and its direct memory access
  (DMA) engine, and says so.
- Added: `Error::ClockNotGated` and `Error::ResetNotAsserted`, the two refusals a teardown names. They
  are new variants of a `#[non_exhaustive]` enum, so matching code needs no change beyond its
  existing wildcard arm.
- Added: four Kani harnesses with falsification patches, for every fixed teardown's order, the
  Ethernet controller's, the teardown walk's assert before its first gate, and an assert's bound on
  status reads. Host tests walk each bring-up plan and then its teardown, and cover a reset that
  never asserts, a gate that drops its write, and an identifier outside its domain.
- The names `tear_down`, `tear_down_gmac0`, `TearDown`, `Gmac0TearDown`, `GateClock` and `AssertReset`
  are provisional, as the names round leaves them.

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
