# Changelog

Dates are UTC. One line per release, what changed and why, so a reader of the diff has the
sentence beside it.

## 0.2.0-pre.1

- Added `GMAC1_TEAR_DOWN`, `PULSE_WIDTH_MODULATION_DIGITAL_TO_ANALOG_CONVERTER_TEAR_DOWN` and
  `AUDIO_DIRECT_MEMORY_ACCESS_TEAR_DOWN`, so those three bring-up plans can be undone. The ruling
  of 2026-12-27 on issue #73 ratifies the names. None has run on a board.
- **Behavior:** `Device::bring_up` now stops at its first failure, as the plan walks do. Clocks and
  parents still run before resets across the whole device, and the error carries the `Counts` of
  the steps taken up to and including the failure. The ruling of 2026-12-27 on issue #73 changed
  this rule: no step is taken once one has failed, because a deassert against a gated clock can
  hang. The earlier rule came with the fold and is in no release of this crate.
- **Behavior:** `IMAGE_SIGNAL_PROCESSOR_SYSTEM_TEAR_DOWN` no longer asserts the image signal processor (ISP)
  network-on-chip reset. It has five steps, not six. Asserting it stalled a VisionFive 2.
- **Breaking:** the 2026-12-26 names round of issue #71 ratifies the combined crate's 806 public
  names, with eight renames. One changes a name that 0.1.1 published:
  `Error::TransmitClockAssignedTwice` becomes `Error::DuplicateTransmitClock`. The other seven
  change names that came with the fold and are in no release of this crate.
  `Part::FirstEthernetPort` becomes `Part::Gmac0EthernetPort`, and `Part::Gmac1EthernetPort` keeps
  its name. `USED_WINDOW_BYTES` becomes `WINDOW_USED_BYTES`, and `Counts::refused` becomes
  `Counts::steps_refused`. `Rate::before` and `Rate::after` become `Rate::clock_word_before` and
  `Rate::clock_word_after`. `PULSE_WIDTH_MODULATION_AUDIO_BRING_UP` becomes
  `PULSE_WIDTH_MODULATION_DIGITAL_TO_ANALOG_CONVERTER_BRING_UP`, and
  `Error::Gmac1TransmitClockAssignedTwice` becomes `Error::DuplicateGmac1TransmitClock`. Every
  public name carries a ratified `Name:` block, and the public parameters keep their spellings.
- **Breaking:** the 2026-12-16 names round of issue #61 rules the remaining public names and
  renames the identifiers it lists: the repeated blocks and acronyms in the clock and reset
  constants, `TransmitParent`, and the camera receiver plans. Every public item carries a `Name:`
  provenance block, and the crate docs state the expansions and kept components.
- Folded: `jh7110_clock_and_reset_devices`'s eight-device table, plans, walks and rates join this
  crate: `WindowName`, `WINDOW_USED_BYTES`, the `Registers` trait with blanket `RegisterAccess<D>`
  implementations, `Part`, `Device`, `DEVICES`, `EthernetTransmitParents`, `Counts`, the plans
  `GMAC1_BRING_UP`, `PULSE_WIDTH_MODULATION_DIGITAL_TO_ANALOG_CONVERTER_BRING_UP` and
  `AUDIO_DIRECT_MEMORY_ACCESS_BRING_UP`, `Device::bring_up`, `Device::set_rate` and `Rate`. The
  crate's `Error` gains the device table's variants, `BringUpError` gains `counts()`, and the plan
  walks and `Device::bring_up` share one `take_step` engine. Rates are bare `u64` hertz with no
  typed adapter.
- Changed: the `Counts` fields and the indexes of `Device::clock`, `reset`, `read_clock` and
  `read_reset` are `usize`, so a plan of 256 or more clocks or resets cannot overflow.
  `BringUpError`'s display message is `the bring-up failed at step {}: {}`.
- `Device::bring_up` takes `maximum_status_reads` directly, so zero reads no status after a reset
  write.
- Added: `Gmac1BringUp`, `Gmac1TransmitParent`, `gmac1_transmit_parent` and
  `EthernetTransmitParents`. The crate has no built-in Ethernet transmit parent; the caller states
  each port's parent through `EthernetTransmitParents`, and a port with none stated answers
  `Error::NoTransmitParent`.
- Added: `Hash` derives on `WindowName`, `Part`, `Device`, `Counts`, `Rate`, `Gmac1BringUp`,
  `Gmac1TransmitParent` and `EthernetTransmitParents`, examples on the moved and new public items,
  and a crate-page example using `?`.
- Added: 35 ported Kani harnesses and `no_reset_is_released_before_every_clock_is_enabled` under
  `device_verification`, with a falsification patch for each, for 64 harnesses in all.
- Added: the Kani harness `after_a_failure_the_device_walk_makes_no_further_write` under
  `device_verification`, and its falsification patch, for 65 harnesses in all.

## 0.1.1 (2026-12-15)

- Added: the image signal processor (ISP) and video output (VOUT) domains, each with a marker
  type (`ImageSignalProcessor`, `VideoOutput`) and a `Domain` constant with its reset offsets,
  counts and window (`IMAGE_SIGNAL_PROCESSOR`, `VIDEO_OUTPUT`). Each domain's documentation names
  the power domain a caller must turn on first, and the power management unit (PMU) writes and
  status read that do it. `DeviceSpecifiers` still reads the three domains it did, so an ISP or
  VOUT specifier is `Other`.
- Added: every clock and reset the upstream bindings give the ISP and VOUT domains is a public
  constant, under `IMAGE_SIGNAL_PROCESSOR_CLOCK_`, `IMAGE_SIGNAL_PROCESSOR_RESET_`,
  `VIDEO_OUTPUT_CLOCK_` and `VIDEO_OUTPUT_RESET_`. Each spells the binding's identifier out as the
  names round in issue #45 did for the other three domains, carries that identifier in
  `#[doc(alias)]`, and says when its word has no gate. The header test checks them as it checks
  the others.
- Added: `IMAGE_SIGNAL_PROCESSOR_SYSTEM_BRING_UP` and `VIDEO_OUTPUT_SYSTEM_BRING_UP`, the system
  (SYS) parent clocks and resets each controller needs, and
  `MIPI_CAMERA_SERIAL_INTERFACE_2_RECEIVER_BRING_UP` and `DISPLAY_CONTROLLER_BRING_UP`, one block in
  each domain. No plan enables a clock whose word has no gate, since such a word reads back with
  bit 31 clear and would stop the walk; a host test walks every fixed plan over windows that drop
  those writes.
- The offsets, counts and window of each new domain cite Linux's clock and reset drivers at
  `torvalds/linux` commit `03b7d7c0643b`, the identifiers cite the upstream bindings, and the
  power domain numbers cite the PMU binding header.
- The Kani harnesses for a clock offset, a reset line and both physical-address pairs now range
  over all five domains, and every-fixed-plan covers the four new plans. Each harness keeps its
  falsification patch.
- The ISP and VOUT names, the marker types, the domain constants and the four plans are
  provisional until a names round settles them. The board run for the new plans is outstanding.
- Docs: the README says the crate implements no clock or reset trait, because demand for the
  `rdif` traits stays in one framework family and they carry dependency weight.
- Added: `clock_hertz` computes any clock's rate from the words a caller reads, back to the
  oscillator, the phase-locked loops (PLLs) and the board clocks the caller supplies. It answers a
  `Result` and never a rate of zero. `RateError` names a clock in no table, a missing word, a
  multiplexer value with no input, a divider field that reads zero and a source rate left at zero. It
  also names a chain longer than the bound, and a divider whose format the sources disagree on
  (`uart3_core`, `uart4_core` and `uart5_core`). It reads the whole 6-bit multiplexer and 24-bit
  divider fields. `ClockWords::new()` starts empty and `with_system`, `with_system_top_group` and
  `with_always_on` add each domain's words. Kani proves the computation total and a zero divider
  refused, each with a falsification patch.
- `one_based_divider`, `advanced_extensible_interface_configuration_0_hertz` and
  `inter_integrated_circuit_5_clock_hertz` keep their 0.1.0 answers: they read a zero divider as
  one, and the two rate functions keep their 2-, 2- and 4-bit field widths.
- Added: `clock_hertz` answers for the ISP and VOUT domains too, through
  `RateClock::image_signal_processor` and `RateClock::video_output` and the `ClockWords` slices
  `with_image_signal_processor` and `with_video_output`. Two board clocks joined the sources a
  chain can end at: `dvp_clk` and `hdmitx0_pixelclk`. Their tables transcribe Linux's ISP and
  VOUT clock drivers at the commit the other tables cite; FreeBSD has no ISP or VOUT clock
  driver at its cited commit. The new names are provisional until a names round settles them.
- Added: a caller can turn a device back off. A `TearDownPlan` holds `TearDownStep`s of two kinds.
  `DisableClock` clears bit 31 and reads the word back. `AssertReset` sets the reset bit and waits for
  the status word to read asserted, within the same bound as a release. `tear_down` walks a
  teardown plan in one domain. `tear_down_gmac0` walks the Ethernet controller's across both. Each
  answers `TearDown`: the steps taken, and whether the device was already down.
- `Step` and `Plan` are unchanged, so the walk's direction is in the plan's type. A bring-up plan
  handed to `tear_down` does not compile, and neither does a teardown plan handed to `bring_up`.
- Added: a teardown plan for each device, the reverse of its bring-up, so that it asserts every
  reset before it gates a clock. They are `ENTROPY_TEAR_DOWN`,
  `POWER_MANAGEMENT_CHIP_BUS_TEAR_DOWN`, `SD_IO_TEAR_DOWN`, `PCI_EXPRESS_SYSTEM_TOP_GROUP_TEAR_DOWN`,
  `IMAGE_SIGNAL_PROCESSOR_SYSTEM_TEAR_DOWN`, `MIPI_CAMERA_SERIAL_INTERFACE_2_RECEIVER_TEAR_DOWN`,
  `VIDEO_OUTPUT_SYSTEM_TEAR_DOWN`, `DISPLAY_CONTROLLER_TEAR_DOWN` and `GMAC0_TEAR_DOWN`. The last
  is a `Gmac0TearDown`, with an always-on half and a system half.
- No plan reverses `PCI_EXPRESS_SYSTEM_BRING_UP`. Its clock and reset are the bus into the whole
  System-Top-Group domain. Every device there shares it, and so do this crate's own words there.
- `ENTROPY_TEAR_DOWN` asserts a reset and gates two clocks that the crypto engine and its direct
  memory access (DMA) engine share, and says so.
- Added: `Error::ClockNotDisabled` and `Error::ResetNotAsserted`, the two refusals a teardown names. They
  are new variants of a `#[non_exhaustive]` enum, so a match with a wildcard arm needs no change.
- Added: six Kani harnesses with falsification patches. They cover every fixed teardown's order and
  the Ethernet controller's. They cover the walk's asserts before its first gate, and an assert's
  bound on status reads. They cover the writes after a refusal, and the bits each write changes.
- Host tests walk each bring-up plan and then its teardown. They cover a reset that never asserts,
  a gate that drops its write, and an identifier outside its domain. Two doctests check that a plan
  of the wrong direction does not compile.
- Added: `TearDownError`, what a teardown that stops answers. It has `BringUpError`'s step index
  and error, and is a type of its own, so an error of one direction does not pass for the other.
- The names round in issue #45 settled every name above.
- Added: every clock and reset the upstream bindings give the system (SYS), System-Top-Group (STG)
  and always-on (AON) domains is a public constant of that domain's `ClockId` or `ResetId`, 233 clocks and 157 resets. Each name spells the
  binding's identifier out, each constant carries that identifier in `#[doc(alias)]`, and the
  crate documentation lists the expansions. The names round in issue #45 settled them.
- Added: `bindings/` holds the two upstream headers from the commit its README names, and a test
  checks every constant's number against them and that every constant passes `Domain::clock_offset`
  or `Domain::reset_bit`.
- Changed: the plans' private constants are public, or take the new names. `STGCLK_SEC_AHB` and
  `STGCLK_SEC_MISC_AHB` are `SYSTEM_TOP_GROUP_CLOCK_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS` and
  `SYSTEM_TOP_GROUP_CLOCK_SECURITY_MISCELLANEOUS_ADVANCED_HIGH_PERFORMANCE_BUS`;
  `SYSCLK_GMAC0_GTXCLK`, `SYSCLK_GMAC0_PTP` and `SYSCLK_GMAC0_GTXC` are
  `SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT_SOURCE`, `SYSTEM_CLOCK_GMAC0_PRECISION_TIME_PROTOCOL` and
  `SYSTEM_CLOCK_GMAC0_GIGABIT_TRANSMIT`; `SYSCLK_I2C5_APB` and `SYSRST_I2C5_APB` are
  `SYSTEM_CLOCK_INTER_INTEGRATED_CIRCUIT_5_ADVANCED_PERIPHERAL_BUS` and
  `SYSTEM_RESET_INTER_INTEGRATED_CIRCUIT_5_ADVANCED_PERIPHERAL_BUS`;
  `SYSTEM_CLOCK_SYSTEM_TOP_GROUP_BUS` and `SYSTEM_RESET_SYSTEM_TOP_GROUP_BUS` are
  `SYSTEM_CLOCK_NETWORK_ON_CHIP_BUS_SYSTEM_TOP_GROUP_ADVANCED_EXTENSIBLE_INTERFACE` and
  `SYSTEM_RESET_NETWORK_ON_CHIP_BUS_SYSTEM_TOP_GROUP_ADVANCED_EXTENSIBLE_INTERFACE`. No alias keeps
  an old spelling: the old names were private, so no release carries them.
- Fixed: clock 11 of the system domain, `SYSTEM_CLOCK_ADVANCED_PERIPHERAL_BUS_FUNCTION`, carried
  the alias `JH7110_SYSCLK_APB_BUS_FUNC`, which names nothing in the binding header. Its alias is
  now the header's `JH7110_SYSCLK_APB_BUS`. The constant keeps its 0.1.0 name and value, so the
  fix is additive.
- Fixed: the package carries `examples/`, which the README points at (issue 31).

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
