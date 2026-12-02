# Changelog

Dates are UTC. One line per release, what changed and why, so a reader of the diff has the
sentence beside it.

## Unreleased

- Breaking: each refusal is an `Error` with `Display` and `core::error::Error`.
  `DevicePlan::from_specifiers` takes a `DeviceProperties` and refuses a property that is not whole
  specifiers or a provider of other than one cell; before, it skipped the rest of the list.
  `WindowLocation::from_regions` takes `PhysicalRegion`s and names why it refused;
  `gmac0_transmit_parent` answers `Option<Step>` or an `Error` that names the defect.
- Breaking: a clock word is a `ClockWord`, whose `with_parent` and `with_divider` refuse a value
  too wide for its field where the free functions cut it to another parent or divider.
- Breaking: `Domain::new` builds a `Domain` and accessors read it; offsets are `u32`.
  `ResetBit`, `RegisterWindow` and `WindowSpelling` are `#[non_exhaustive]`, and
  `RegisterWindow::spellings` is a slice.
- Removed: `BringUpReport` and the board-specific reset items of the power management integrated
  circuit (PMIC): `PowerManagementChipBus`, the PMIC compatibles and reset register, `StandardMode`
  and `standard_mode_100_kilohertz`. They belong to the caller that drives the board.

## 0.1.0-pre.1

- First version.

## BUGS

- The template's lag check guards the CI pin, not this file; a change that matters to a user of
  the crate belongs in a release line here.
