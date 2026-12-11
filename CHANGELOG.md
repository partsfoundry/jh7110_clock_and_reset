# Changelog

Dates are UTC. One line per release, what changed and why, so a reader of the diff has the
sentence beside it.

## Unreleased

- Added: every clock and reset the upstream bindings give the system (SYS), System-Top-Group (STG)
  and always-on (AON) domains is a public constant of that domain's `ClockId` or `ResetId`, 233 clocks and 157 resets. Each name spells the
  binding's identifier out, each constant carries that identifier in `#[doc(alias)]`, and the
  `names` module lists the expansions. The names are provisional.
- Added: `bindings/` holds the two upstream headers from the commit its README names, and a test
  checks every constant's number against them and that every constant passes `Domain::clock_offset`
  or `Domain::reset_bit`.
- Changed: the plans' private constants are public, or take the new names. `STGCLK_SEC_AHB` and
  `STGCLK_SEC_MISC_AHB` are `SYSTEM_TOP_GROUP_CLOCK_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS` and
  `SYSTEM_TOP_GROUP_CLOCK_SECURITY_MISCELLANEOUS_ADVANCED_HIGH_PERFORMANCE_BUS`;
  `SYSCLK_GMAC0_GTXCLK`, `SYSCLK_GMAC0_PTP` and `SYSCLK_GMAC0_GTXC` are
  `SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT_CLOCK`, `SYSTEM_CLOCK_GMAC0_PRECISION_TIME_PROTOCOL` and
  `SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT`; `SYSCLK_I2C5_APB` and `SYSRST_I2C5_APB` are
  `SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_5_ADVANCED_PERIPHERAL_BUS` and
  `SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_5_ADVANCED_PERIPHERAL_BUS`;
  `SYSTEM_CLOCK_SYSTEM_TOP_GROUP_BUS` and `SYSTEM_RESET_SYSTEM_TOP_GROUP_BUS` are
  `SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_SYSTEM_TOP_GROUP_ADVANCED_EXTENSIBLE_INTERFACE` and
  `SYSTEM_RESET_NETWORK_ON_CHIP_BUS_SYSTEM_TOP_GROUP_ADVANCED_EXTENSIBLE_INTERFACE`. No alias keeps
  an old spelling: no release carries the crate yet.

## 0.1.0 (2026-12-10)

- First version. The register offsets, bit fields and bring-up plans of the JH7110's clock and
  reset generator in its STG (System-Top-Group), SYS (system) and always-on domains. Each carries
  its domain's type, so a clock or reset of one domain handed to another does not compile. `bring_up`
  walks a plan through a caller's register access, and `DeviceSpecifiers` reads either of the
  chip's two device trees' clock and reset specifiers into those steps. Kani harnesses prove its
  claims, and each carries a patch that makes it fail.

## BUGS

- The template's lag check guards the CI pin, not this file; a change that matters to a user of
  the crate belongs in a release line here.
