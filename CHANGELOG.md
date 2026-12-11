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
  `POWER_MANAGEMENT_CHIP_BUS_TEAR_DOWN`, `SD_IO_TEAR_DOWN`, `PCI_EXPRESS_SYSTEM_TEAR_DOWN`,
  `PCI_EXPRESS_SYSTEM_TOP_GROUP_TEAR_DOWN` and `GMAC0_TEAR_DOWN` (with `Gmac0TearDown`).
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

## 0.1.0-pre.5

- Breaking: the release names round. `Error::ResetNotReleased` is `ResetNotDeasserted`,
  `Error::NoRegisterEntries` is `RegisterEntriesAbsent`, `ResetBitPhysicalAddress` is
  `ResetBitPhysicalAddresses`, and `Domain::reset_bit_physical_address` is
  `reset_bit_physical_addresses`; the fields keep their names. The maintainers ruled these names
  (2026-12-09).
- Breaking: every public field named `phandle` is `pointer_handle` (`Error::ProviderNotOneCell`,
  `ProviderCellsUnreadable`, `SpecifierNotAStep`, `TransmitParentNotAnInput` and
  `DeviceSpecifier::Other`), with `#[doc(alias = "phandle")]` so the specification term stays
  findable, and the `id` field of `Error::TransmitParentNotAnInput` is `clock`. The maintainers
  ruled these names (2026-12-09).
- Breaking: the `maximum_polls` parameter of `bring_up`, `bring_up_gmac0` and `bring_up_specifiers`
  is `maximum_status_reads`. The name is provisional.
- No aliases for the old spellings: the crate has no release yet. Display texts keep their wording.

## 0.1.0-pre.4

- Breaking: the names round. `Domain::reset_assert` and `reset_status` are `reset_assert_offset` and
  `reset_status_offset`, and `Domain::resets` and `clocks` are `reset_count` and `clock_count`;
  `Domain::new` takes its parameters under the same names. `BringUpError::step` is `step_index`,
  and `BringUpError::cause` and `into_cause` are `error` and `into_error`, as
  `std::io::IntoInnerError` names its own (and the inherent method no longer shadows the
  deprecated `core::error::Error::cause`). The maintainers ruled these names (2026-12-09).
- Breaking: the `polls` parameter of `bring_up`, `bring_up_gmac0` and `bring_up_specifiers` is
  `maximum_polls`; `Error::MoreParentsThanClocks` carries `clock_count` and `parent_count`, and
  `Error::RegisterNamePastEntries` carries `entry_count`. The names are provisional.
- Breaking: the constant `GMAC0_TRANSMIT_PARENT_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX` is gone,
  since it duplicated `TransmitParent::ReducedMediaIndependentInterfaceRtx`; use the variant.
  The removal is provisional.

## 0.1.0-pre.3

- Added: the crate carries a plan out. `bring_up` walks a `Plan<D>` through a caller's
  `RegisterAccess<D>`, `bring_up_gmac0` walks `Gmac0BringUp` through the system (SYS) and always-on windows,
  and `bring_up_specifiers` walks what a node's `clocks` and `resets` name through all three. Each
  enables each clock and reads its word back, selects each parent, and releases each reset, then
  reads its status word at most `polls` times. Each stops at the first failure, undoes nothing,
  and answers `Result<BringUp, BringUpError<E>>`: the steps taken and whether the device was up
  before the walk, or the step that stopped it and why. Before, every caller walked the plans by
  hand. The maintainers ruled the six doors of this interface (1231 D1 to D6); the names are
  provisional.
- Added: `Error::ClockNotEnabled`, `ResetNotReleased`, `ClockOutsideDomain`, `ResetOutsideDomain`
  and `SpecifierNotAStep`, the causes a walk names.
- Added: `examples/entropy_bring_up.rs`, the walk of the true random number generator (TRNG) against a register file in memory.
- Breaking: `DeviceProperties` is `#[non_exhaustive]` and its fields are private. Build it with
  `DeviceProperties::new().with_clocks(c).with_resets(r)` and read it with `clocks()` and
  `resets()`, each `Option<&[u8]>`. A property the node does not state is one the caller does not
  name. A later property is a new method, not a break. The maintainers ruled this shape (1212 D3).

## 0.1.0-pre.2

- Breaking: `Gmac0BringUp::with_transmit_parent` takes a `TransmitParent`, an enum of the two inputs of
  `gmac0_tx`'s parent multiplexer, in place of any always-on `Step`. `gmac0_transmit_parent` answers
  `Option<TransmitParent>`, `GMAC0_TRANSMIT_PARENT_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX` is a
  `TransmitParent`, and `TransmitParent::step` gives the `Step`. A step that is not a transmit parent no longer
  compiles. The maintainers ruled a compile-time type and not a `Result`; the three names are provisional.
- Added: examples on the rate functions, `gmac0_transmit_parent` and `DeviceSpecifiers::new`.
- Added: `#![forbid(unsafe_code)]`.
- Fixed: the package carries `CHANGELOG.md` and `falsifications/`, which the README points at.

- Breaking: each domain is a marker type (`System`, `SystemTopGroup`, `AlwaysOn`), and clocks,
  resets, steps and plans carry it: `ClockId<D>`, `ResetId<D>`, `Step<D>`, `Plan<D>`, `Domain<D>`.
  A clock of one domain handed to another, or a reset where a clock belongs, no longer compiles.
  The four `SYSTEM_CLOCK_*` word numbers of the I2C5 rate chain are `ClockId<System>`; before, each
  was a `u32` that any domain's arithmetic took.
  OpenBSD's `stfclock.c` and `ofw_clock.c` pair a provider with an index at run time; here the
  type parameter does it.
- Breaking: `RegisterWindow<D>` and `WindowLocation<D>` carry the domain, their fields are private
  and accessors read them. `RegisterWindow::locate` replaces `WindowLocation::from_regions` and
  refuses another window's spelling (`Error::SpellingOfAnotherWindow`), so a location of one domain
  is never made from another's.
- Added: `Domain::clock_physical_address` and `Domain::reset_bit_physical_address` (a
  `ResetBitPhysicalAddress`) add a domain's offsets to a location of the same domain, and
  refuse a word outside the window, past the last address or not aligned. Before, each caller added a base of any domain to an offset.
  `clock_offset` and `reset_bit` refuse a caller's own domain whose arithmetic overflows.
- Breaking: the Ethernet controller's plan is `GMAC0_BRING_UP`, a `Gmac0BringUp` whose
  `steps` iterates over the steps in order, each a `Gmac0Step` tagged with its domain. Its fields are
  private, and `with_transmit_parent` adds the board's transmit parent. It replaces
  `GMAC0_SYSTEM_BRING_UP` and `GMAC0_ALWAYS_ON_BRING_UP`.
- Breaking: `DeviceSpecifiers` replaces `DevicePlan` and `DevicePlan::from_specifiers`. It takes a
  `DeviceProperties`, walks a node's specifiers in place with no capacity, yields a typed step or
  another provider's specifier for each, and splits the vendor tree's numbering across the
  domains. `validate()` answers the first error before the driver acts on anything. A malformed
  specifier, a JH7110 provider of other than one cell, or an unreadable `#clock-cells`
  (`Error::ProviderCellsUnreadable`) is an error; before, the walk skipped the rest of the list.
  `DeviceSpecifier` is `#[non_exhaustive]`.
  OpenBSD's `clock_enable_all` and `reset_deassert_all` act on each entry during the walk; here the
  driver acts.
- Breaking: `inter_integrated_circuit_5_clock_frequency` is `inter_integrated_circuit_5_clock_hertz`.
- Breaking: each refusal is an `Error` with `Display` and `core::error::Error`.
  Finding a window in a tree takes `PhysicalRegion`s and names why it refused;
  `gmac0_transmit_parent` answers `Option<TransmitParent>` or an `Error` that names the defect.
- Breaking: a clock word is a `ClockWord`, whose `with_parent` and `with_divider` refuse a value
  too wide for its field where the free functions cut it to another parent or divider.
- Breaking: `Domain::new` builds a `Domain` and accessors read it; offsets are `u32`.
  `ResetBit` and `WindowSpelling` are `#[non_exhaustive]`.
- Fixed: the clock multiplexer field is six bits, 29:24, as the manual's `clk_mux_sel` gives it
  (`CLOCK_MULTIPLEXER_MASK` was `0x0f00_0000`, now `0x3f00_0000`). `with_parent` accepts parents
  up to 63 and clears bits 29:28 when it selects a parent. Before, the field was four bits: a
  parent from 16 to 63 did not fit it, and a parent write kept bits 29:28 as it found them.
- Citations: every value cites the manual, the upstream device-tree bindings or the BSD drivers.
- Removed: `BringUpReport` and the board-specific reset items of the power management integrated
  circuit (PMIC): `PowerManagementChipBus`, the PMIC compatibles and reset register, `StandardMode`
  and `standard_mode_100_kilohertz`. They belong to the caller that drives the board.

## 0.1.0-pre.1

- First version.

## BUGS

- The template's lag check guards the CI pin, not this file; a change that matters to a user of
  the crate belongs in a release line here.
