# Changelog

Dates are UTC. One line per release, what changed and why, so a reader of the diff has the
sentence beside it.

## Unreleased

- Docs: the README states that the crate implements no clock or reset trait, and why.
  `rdif-clk` requires `get_rate` and `set_rate` for every clock, `rdif-reset` requires `assert`,
  and embedded-hal 1.0 defines neither. The question comes back when a driver outside the crate
  wants an adapter.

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
