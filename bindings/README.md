# The binding headers this crate checks its names against

`clock/starfive,jh7110-crg.h` and `reset/starfive,jh7110-crg.h` are the upstream Linux device-tree
bindings, copied unmodified from `torvalds/linux` at commit
`03b7d7c0643bfc79f56f3b94ba170b808d483b79` (2026-12-11). Each carries its own
`SPDX-License-Identifier: GPL-2.0 OR MIT` and copyright lines.

The reset header is byte-identical to the copy FreeBSD carries at
`f5f924ebd30937ca3935e2ed65c434a75f05b5ef`, which is the revision this crate's other citations use.

`src/identifiers/tests.rs` reads both files and checks every clock and reset constant's number
against them, so a constant that drifts from the binding fails the build. The files are also what
`Cargo.toml`'s `include` ships, since the test reads them at compile time.
