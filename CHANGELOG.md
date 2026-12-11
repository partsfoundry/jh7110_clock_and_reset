# Changelog

Dates are UTC. One line per release, what changed and why, so a reader of the diff has the
sentence beside it.

## Unreleased

- Added: the image signal processing (ISP) and video output (VOUT) domains, each with a marker
  type (`ImageSignalProcessing`, `VideoOutput`) and a `Domain` constant with its reset offsets,
  counts and window (`IMAGE_SIGNAL_PROCESSING`, `VIDEO_OUTPUT`). Each domain carries every clock
  and reset the upstream bindings name, and the window's spellings in both device trees.
  `DeviceSpecifiers` still reads the three domains it did, so an ISP or VOUT specifier is `Other`.
- Added: `IMAGE_SIGNAL_PROCESSING_SYSTEM_BRING_UP` and `VIDEO_OUTPUT_SYSTEM_BRING_UP`, the system
  (SYS) parent clocks and resets each controller needs, and `MIPI_CSI_RECEIVER_BRING_UP` and
  `DISPLAY_CONTROLLER_BRING_UP`, one block in each domain. Each domain's constant names the power
  domain a caller must turn on first, and the power management unit (PMU) register and bit that
  does it.
- The offsets, counts and window of each new domain cite Linux's clock and reset drivers at
  `torvalds/linux` commit `03b7d7c0643b`, and the identifiers cite the upstream bindings.
- The Kani harnesses for a clock offset, a reset line and both physical-address pairs now range
  over all five domains, and every-fixed-plan covers the four new plans. Each harness keeps its
  falsification patch.
- The names `ImageSignalProcessing`, `VideoOutput`, the domain constants and the four plans are
  provisional, as the names round leaves them. The board run for the two new plans is outstanding.

## 0.1.0 (2026-12-10)

- First version. The register offsets, bit fields and bring-up plans of the JH7110's clock and
  reset generator in its STG (System-Top-Group), SYS (system) and always-on domains. The domain
  types each one, so a clock or reset of one domain handed to another does not compile. `bring_up`
  walks a plan through a caller's register access, and `DeviceSpecifiers` reads either of the
  chip's two device trees' clock and reset specifiers into those steps. Kani harnesses prove its
  claims, and each carries a patch that makes it fail.

## BUGS

- The template's lag check guards the CI pin, not this file; a change that matters to a user of
  the crate belongs in a release line here.
