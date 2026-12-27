# jh7110_clock_and_reset

[![crates.io](https://img.shields.io/crates/v/jh7110_clock_and_reset.svg)](https://crates.io/crates/jh7110_clock_and_reset)
[![docs.rs](https://img.shields.io/docsrs/jh7110_clock_and_reset)](https://docs.rs/jh7110_clock_and_reset)
[![check](https://github.com/partsfoundry/jh7110_clock_and_reset/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/partsfoundry/jh7110_clock_and_reset/actions/workflows/ci.yml?query=branch%3Amain)
[![proofs](https://github.com/partsfoundry/jh7110_clock_and_reset/actions/workflows/proofs.yml/badge.svg?branch=main)](https://github.com/partsfoundry/jh7110_clock_and_reset/actions/workflows/proofs.yml?query=branch%3Amain)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/partsfoundry/jh7110_clock_and_reset#license)
[![minimum Rust version](https://img.shields.io/badge/rust-1.88%2B-blue.svg)](https://github.com/partsfoundry/jh7110_clock_and_reset/blob/main/Cargo.toml)

The logic of the clock and reset generator in the StarFive JH7110, the RISC-V system-on-chip of the
VisionFive 2. It holds the register offsets and bit fields of the STG (System-Top-Group), `AON`
(always-on), SYS (system), ISP (image signal processor) and VOUT (video output) domains, and what
each of the chip's two device trees calls the controllers. It holds bring-up and teardown plans
for the TRNG (true random number generator), both gigabit media access controllers (GMAC), and
Secure Digital (SD) and MultiMediaCard (MMC) controllers. It also holds plans for the I2C bus of
the PMIC (power management integrated circuit), the pulse-width-modulation audio converter, the
direct memory access (DMA) engine, the camera receiver and the display controller. It holds
the Ethernet transmit clock's parent as a tree assigns it, and a rate tree for every clock of the
five domains. It carries a plan out in one call, in either direction, and waits
for each reset within a bound you give. It never maps a register: you map the window and implement
`RegisterAccess` with volatile accesses, or `Registers` for the device table, and the walk says
which word, which bit and in what order. It is `no_std`, depends on nothing, and its tests run on
the host.

## EXAMPLES

```rust
fn main() -> Result<(), &'static str> {
    use jh7110_clock_and_reset::{
        bring_up, is_deasserted, ClockId, PhysicalRegion, RegisterAccess, ResetId, Step,
        SystemTopGroup, ENTROPY_BRING_UP, SYSTEM_TOP_GROUP, SYSTEM_TOP_GROUP_WINDOW,
    };
    use std::collections::HashMap;

    // The vendor clkgen node: three windows, found by name.
    let region = |base_physical_address, size_bytes| PhysicalRegion { base_physical_address, size_bytes };
    let regions = [region(0x1302_0000, 0x1_0000), region(0x1023_0000, 0x1_0000), region(0x1700_0000, 0x1_0000)];
    let names = Some(&b"sys\0stg\0aon\0"[..]);
    let vendor = &SYSTEM_TOP_GROUP_WINDOW.spellings()[1];
    let location = SYSTEM_TOP_GROUP_WINDOW.locate(vendor, &regions, names)
        .unwrap_or(SYSTEM_TOP_GROUP_WINDOW.fallback());
    assert_eq!(location.base_physical_address(), 0x1023_0000);

    // The TRNG's plan: two clocks, then one reset, all of the STG domain.
    assert_eq!(ENTROPY_BRING_UP.steps()[2], Step::DeassertReset(ResetId::new(3)));
    assert_eq!(SYSTEM_TOP_GROUP.clock_physical_address(&location, ClockId::new(15)), Some(0x1023_003c));
    let reset = SYSTEM_TOP_GROUP
        .reset_bit_physical_addresses(&location, ResetId::new(3))
        .ok_or("reset 3 is inside the window")?;
    assert_eq!((reset.assert_physical_address, reset.status_physical_address), (0x1023_0074, 0x1023_0078));
    assert!(is_deasserted(0b1000, reset.mask));

    // Carry the plan out against a register file in memory: a map from offset to word, whose
    // status word reads a line released once its assert bit is clear.
    struct Memory(HashMap<u32, u32>);
    impl RegisterAccess<SystemTopGroup> for Memory {
        fn read(&mut self, offset: u32) -> u32 {
            self.0.get(&offset).copied().unwrap_or(0)
        }
        fn write(&mut self, offset: u32, value: u32) {
            self.0.insert(offset, value);
            if offset == 0x74 {
                self.0.insert(0x78, !value);
            }
        }
    }
    let mut window = Memory(HashMap::from([(0x74, u32::MAX)]));
    let done = bring_up(&SYSTEM_TOP_GROUP, ENTROPY_BRING_UP, &mut window, 1000)
        .map_err(|_| "the TRNG did not come up")?;
    assert_eq!(done.steps_taken(), 3);
    assert_eq!(window.0[&0x3c], 1 << 31);
    Ok(())
}
```

The crate also holds an eight-device table keyed by each block's register base: the TRNG, both
GMAC ports, both SD/MMC controllers, I2C5, the pulse-width-modulation audio converter and the DMA
engine. `Device::at` finds a row by base, `Device::bring_up` runs every clock and parent step then
every reset step to its end, and `Device::set_rate` programs the one rated clock a client may set.
`Registers` picks a window at run time by `WindowName`, where `RegisterAccess<D>` ties one window to
one domain at compile time; both traits share one `take_step` engine and every blanket
`RegisterAccess<D>` implementation forwards to `Registers`. The crate has no built-in Ethernet transmit parent: the
caller states each port's parent in `EthernetTransmitParents`, and a port with none stated answers
`Error::NoTransmitParent`.

```rust
use jh7110_clock_and_reset::{
    Device, DEVICES, EthernetTransmitParents, Part, Registers, WindowName,
};

// The TRNG's register base, as the device tree's `reg` gives it.
let trng = Device::at(0x1600_c000).expect("the TRNG is in the table");
assert!(matches!(trng.parts, [Part::SystemTopGroup(_)]));
assert!(trng.rated_clock.is_none());
assert!(Device::at(0x1000_0000).is_none());
assert!(trng.clock(usize::MAX).is_none());
assert_eq!(DEVICES.len(), 8);

/// Windows that drop every store and read zero, as a gated block does.
struct Dead;
impl Registers for Dead {
    fn is_held(&self, _window: WindowName) -> bool { true }
    fn read(&mut self, _window: WindowName, _offset: u32) -> u32 { 0 }
    fn write(&mut self, _window: WindowName, _offset: u32, _value: u32) {}
}
let error = trng.bring_up(&mut Dead, 1000, EthernetTransmitParents::default())
    .expect_err("no clock runs");
assert_eq!(error.counts().clocks_in_plan, 2);
assert_eq!(error.counts().clocks_running, 0);
```

A bring-up that leaves a clock gated or a reset held answers `BringUpError`, whose `counts()`
reports the finished counts and whose `step_index()` names the first failed step. The plan walks
still stop at the first failure, while `Device::bring_up` runs every step and keeps the first
failure. A missing Ethernet transmit parent refuses the port before any access, with default counts.

A caller that needs a device's input rate reads that clock's word and the words of each parent on
its chain. It supplies the oscillator, the phase-locked loops (PLLs) and any board clocks.
`clock_hertz` answers a `Result` and never a rate of zero. Each refusal is a named `RateError`.
It refuses a missing word, a multiplexer value with no input, a divider field that reads zero and
a source rate left at zero. It also refuses the three universal asynchronous receiver-transmitter (UART)
core clocks, whose divider format the sources disagree on.

```rust
use jh7110_clock_and_reset::{
    clock_hertz, ClockSourceRates, ClockWords, RateClock,
    SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0,
};

// The SYS words at 0x14 (`bus_root`) and 0x1c (`axi_cfg0`), and PLL2's rate from the caller.
let mut system = [0u32; 8];
system[5] = 1 << 24; // `bus_root` selects PLL2.
system[7] = 2;       // `axi_cfg0` divides by 2.
let words = ClockWords::new().with_system(&system);
let mut rates = ClockSourceRates::new(24_000_000);
rates.phase_locked_loop_2_hertz = 1_188_000_000;
assert_eq!(
    clock_hertz(
        RateClock::system(SYSTEM_CLOCK_ADVANCED_EXTENSIBLE_INTERFACE_CONFIGURATION_0),
        &words,
        &rates,
    ),
    Ok(594_000_000),
);
```

`clock_hertz` reads a zero divider field differently from the two rate functions of 0.1.0. It
refuses one, where OpenBSD, FreeBSD and Linux answer 0. `one_based_divider`,
`advanced_extensible_interface_configuration_0_hertz` and `inter_integrated_circuit_5_clock_hertz`
read a zero field as a divider of one, as they did in 0.1.0, and they also keep 0.1.0's field
widths (2, 2 and 4 bits) where `clock_hertz` reads the whole 24-bit field.

`bring_up` takes a plan's steps in order through your window. For `EnableClock` it sets bit 31 of the
clock's word and reads the word back. For `SelectParent` it replaces the parent field. For
`DeassertReset` it clears the line's bit in the assert word, then reads the status word at most
`maximum_status_reads` times until `is_deasserted`. It stops at the first failure and undoes nothing. Its
`BringUpError` names the step index and the error: a clock that reads back off, a reset that never reads
released, an identifier outside its domain or a parent too wide. Every step is idempotent, so a
second call after a fix finishes. `bring_up_gmac0` walks the Ethernet controller's plan across the
SYS and `AON` windows, and `bring_up_specifiers` walks what a node's `clocks` and `resets` name.
`examples/entropy_bring_up.rs` prints each access of the TRNG's walk. A caller implementing
`Registers` once can call both the device table and every plan walk; on a concrete type with both
traits in scope, call `Registers::read(&mut windows, ..)` or use a generic `&mut impl Registers`.

`tear_down` is the other direction. It takes a `TearDownPlan`, a type of its own, so a plan of the
wrong direction does not compile. `DisableClock` clears bit 31 and reads the word back. `AssertReset`
sets the line's bit and waits for the status word to read asserted. A teardown that stops answers a
`TearDownError`, which names the step as `BringUpError` does. Each device has a teardown plan
that reverses its bring-up, asserting every reset before it gates a clock (the ISP's SYS plan leaves
one reset released; see BUGS). Each takes its bring-up plan's name, with `TEAR_DOWN`.
`tear_down_gmac0` walks the Ethernet controller's across both windows. No plan
turns off `PCI_EXPRESS_SYSTEM_BRING_UP`'s bus, which every STG device shares.

A caller that walks by hand uses `clock_physical_address` and
`reset_bit_physical_addresses`, which answer `None` for a word that is not whole inside the window;
`clock_offset` and `reset_bit` give the same words as offsets.

Each domain is a type: `System`, `SystemTopGroup`, `AlwaysOn`, `ImageSignalProcessor` and
`VideoOutput`. A clock is a `ClockId<D>`, a reset a `ResetId<D>`, a step a `Step<D>`, a plan a
`Plan<D>`, a window a `RegisterWindow<D>` and where it is a `WindowLocation<D>`. The compiler
refuses an STG clock handed to the SYS domain's `clock_offset`, and the SYS window's location
handed to the STG domain's `clock_physical_address`. It also refuses a reset where a step wants a
clock. The
Ethernet controller spans the SYS and `AON` domains, so its plan is `Gmac0BringUp`.
Its `steps()` yields each step in walk order, tagged with its domain, and `with_transmit_parent`
adds the board's transmit parent. OpenBSD pairs a
provider with an index at run time, `clock_enable_cells` in [`ofw_clock.c`][openbsd-ofw-clock]
finding the provider; this crate carries the domain as a type parameter instead.

[openbsd-ofw-clock]: https://github.com/openbsd/src/blob/67bfa48e18f3f4f81c6fac4fde6b56b5a5ffc2c1/sys/dev/ofw/ofw_clock.c
[openbsd-stfclock]: https://github.com/openbsd/src/blob/67bfa48e18f3f4f81c6fac4fde6b56b5a5ffc2c1/sys/arch/riscv64/dev/stfclock.c

## What is proven

Kani harnesses (`cargo kani`, stock Kani) prove field and window bounds, the order of every fixed
plan and teardown, and the device table's own-word stores, index lookups, rate bound and two PLL2
refusals. They prove that each walk writes only the bits its steps name and that the combined
device walk writes every clock before the first reset write, and that `clock_hertz` answers with a
rate or a refusal. There are 64 harnesses, each with a falsification patch under `falsifications/`.
[`docs/what-is-proven.md`](docs/what-is-proven.md) lists each property and its limits.

## The two device trees

The upstream device tree names one controller node per domain, and the vendor U-Boot tree names a
clock node and one reset node, each carrying the windows its `reg-names` tells apart.
`RegisterWindow::locate` picks a window by name, never by position, and `DeviceSpecifiers` walks a
node's `clocks` and `resets` as typed steps. [`docs/device-trees.md`](docs/device-trees.md) covers
both trees and the walk's refusals.

## Every clock and reset in the bindings

The five domains' 265 clocks and 181 resets are public constants, each spelling the binding's
identifier out and carrying it in `#[doc(alias)]`. A test checks every number against the upstream
headers under `bindings/`. [`docs/clock-and-reset-names.md`](docs/clock-and-reset-names.md)
describes the names.

## Build, test and prove

You need `git`, a Rust toolchain installed with [rustup](https://rustup.rs) at or above the
minimum version at the foot of this page, and a C linker (`cc`) for the host tests. Get the source
and build from its top directory:

```sh
git clone https://github.com/partsfoundry/jh7110_clock_and_reset
cd jh7110_clock_and_reset
cargo build
cargo test
rustup target add riscv64imac-unknown-none-elf aarch64-unknown-none-softfloat x86_64-unknown-none
cargo build --lib --target riscv64imac-unknown-none-elf
cargo build --lib --target aarch64-unknown-none-softfloat
cargo build --lib --target x86_64-unknown-none
```

The crate has no feature or dependency: a plain `cargo test` runs every unit test and doctest, and
CI builds the three bare-metal targets.

### Running the proofs

The proofs need Kani, which `rustup` does not install. Run `cargo install --locked kani-verifier
--version 0.68.0`, then `cargo kani setup`. Both need network access. `cargo install` builds only
Kani's small installer. Setup downloads Kani's release bundle and the nightly Rust toolchain Kani
is pinned to, and then holds about 485 megabytes in `~/.kani` and 1.5 gigabytes in `~/.rustup`.
From empty Cargo and rustup directories the install took 4 seconds and setup 22. CI uses version
0.68.0, and another version may verify differently. Then run every harness:

```sh
cargo kani
```

The harnesses outlast one CI job's 20-minute budget, so CI splits them into four shards; they
peak near 14.5 gigabytes, as `/usr/bin/time -v cargo kani` (Linux only) measured on an x86_64
host. The transmit parent harness takes about 397 seconds and sets that peak, so use a machine
with 16 gigabytes. `clock_rate_is_total` takes about 112 seconds.
`a_walk_selects_a_parent_before_it_enables_that_clock` takes about 105 seconds, and
`no_reset_is_released_before_every_clock_is_enabled` about 106 seconds. The GMAC0 (gigabit media
access controller 0) bring-up order harness takes about 146 seconds. The first Ethernet port's
read-reset, clock-past, read-clock and reset-past harnesses take about 240, 182, 162 and 139
seconds, and each other harness takes about a minute or less. To run one harness, give its full
path, because `--exact` refuses a bare name:

```sh
cargo kani --harness verification::a_clock_offset_is_one_of_the_domains_own_words --exact
```

A passing run prints alarming lines that mean nothing: two warnings, `use of an unstable feature`
for `register_tool` and `Found the following unsupported constructs`. Some checks read
`Status: UNREACHABLE`, and some read `internal error: entered unreachable code` with
`Status: SUCCESS`. Many `aborting path on assume(false)` lines are paths Kani discards on purpose.
The answer is the last line, `Complete - 64 successfully verified harnesses, 0 failures, 64 total.`,
and `cargo kani` exits 0.

### Running one falsification patch

Each file in `falsifications/` applies a small defect that turns its harness red; it needs a git
checkout. Apply one from the top directory, confirm the proof fails, then revert it before the next:

```sh
git apply -p1 falsifications/device_verification.reset_past_the_devices_own_answers_none_for_the_entropy_source.patch
cargo kani --harness device_verification::reset_past_the_devices_own_answers_none_for_the_entropy_source --exact
git checkout -- src
```

The failing run prints a `Failed Checks:` line with the assertion's message and
`VERIFICATION:- FAILED`. It ends with
`Complete - 0 successfully verified harnesses, 1 failures, 1 total.`, and `cargo kani` exits 1.
Each patch's opening lines name the assertion it expects to fail; the transmit parent patch fails
inside its harness's helper, `transmit_parent_is_an_input`.

### Checking the minimum Rust version

```sh
rustup toolchain install 1.88 --profile minimal
rustup target add --toolchain 1.88 riscv64imac-unknown-none-elf aarch64-unknown-none-softfloat x86_64-unknown-none
cargo +1.88 test
cargo +1.88 build --lib --target riscv64imac-unknown-none-elf
```

Repeat the last line for the other two targets. The proofs use Kani's own toolchain, not this one.

## Using it

Add it to a project:

```sh
cargo add jh7110_clock_and_reset
```

or name it in `Cargo.toml`:

```toml
[dependencies]
jh7110_clock_and_reset = "0.1"
```

## Clock and reset traits

The crate implements no clock or reset trait and has no feature for one. A caller that already
speaks such a trait writes a small adapter over the public pieces. [`docs/clock-and-reset-traits.md`](docs/clock-and-reset-traits.md)
gives the reasons and where an adapter belongs.

## Hardware evidence

Version 0.1.0-pre.5 (tag `v0.1.0-pre.5`, commit `bef6a0c`) has run on a VisionFive 2 (JH7110). The
TRNG's clocks 15 and 16 were gated and its reset 3 held asserted. `bring_up` of `ENTROPY_BRING_UP`
over the STG window then answered `BringUp { steps_taken: 3, was_already_up: false }`. Both clock
words read `0x80000000` after the walk, the reset's status bit read released, and the TRNG then
gave 32 bytes.

Commit `0f8719bc` (after tag `v0.1.1`) ran on a VisionFive 2 (printed circuit board (PCB) revision
`0xb2`, U-Boot 2021.10, OpenSBI 1.2) on 2026-12-27 UTC, one run. The check gated each plan's clocks
and asserted its resets first, except the ISP and display network-on-chip port, which it left as
the firmware had it. Plans are named as they are on `main` today.

| plan | bring up | tear down | bring up again |
|---|---|---|---|
| `GMAC0_BRING_UP` | 8 of 8 steps | 8 of 8 | 8 of 8 |
| `SD_IO_BRING_UP`, both slots | 3 of 3 each | not run | not run |
| `PCI_EXPRESS_SYSTEM_BRING_UP` | 2 of 2 | none exists | not run |
| `IMAGE_SIGNAL_PROCESSOR_SYSTEM_BRING_UP` | 6 of 6 | 5 of 5, see below | 6 of 6 |
| `VIDEO_OUTPUT_SYSTEM_BRING_UP` | 7 of 7 | 7 of 7 | 7 of 7 |
| `MIPI_CAMERA_SERIAL_INTERFACE_2_RECEIVER_BRING_UP` | 11 of 11 | 11 of 11 | 11 of 11 |
| `DISPLAY_CONTROLLER_BRING_UP` | 8 of 8 | 8 of 8 | 8 of 8 |

The ISP teardown figure is from a second run, also one run, of the five-step plan: it gates the
network-on-chip port's clock and leaves its reset released (see BUGS).

Later on 2026-12-27 UTC, version 0.1.1 (tag `v0.1.1`), one run each, clocks gated and resets held
first:

- `SD_IO_BRING_UP`, both slots: not already up, and an embedded MultiMediaCard (eMMC) and a
  microSD card were then read.
- `GMAC0_BRING_UP`: 6 clocks and 2 resets, not already up, then a 1000 Mbit/s link and a Dynamic
  Host Configuration Protocol (DHCP) lease. The Ethernet driver in that build carried an unmerged
  patch.
- The two PCIe port plans of the top-group domain: 3 clocks and 6 resets each, then a configuration
  read on each port. `PCI_EXPRESS_SYSTEM_BRING_UP` found itself already up in that run. The kernel
  build carried an unmerged fix.

The same day, at commit `0f8719bc`, `clock_hertz` gave 49,500,000 Hz for `pwm_apb`, and a counter on
it measured 49,500,004 Hz. The display controller read chip model `0x8200`, revision `0x5720`. The
camera receiver's device configuration register (`DEVICE_CFG` in Linux's driver) read `0x84210044`.

Every walk answered `was_already_up: false` or `was_already_down: false`, and the clock and reset
words read back in the state asked for. The check powered the ISP and VOUT domains through the PMU
(power management unit) first. All twelve ISP and VOUT clocks with no gate read bit 31 clear. The
first word of the camera receiver (`0x1980_0000`) then read `0x84210044`, and of the display
controller (`0x2940_0000`) `0x00000900`.

## BUGS

- The board runs above are each one run, on one board. The `SD_IO_TEAR_DOWN`, Peripheral Component
  Interconnect (PCI) Express (PCIe),
  `POWER_MANAGEMENT_CHIP_BUS_TEAR_DOWN` and `ENTROPY_TEAR_DOWN` plans have not run on a board.
- `IMAGE_SIGNAL_PROCESSOR_SYSTEM_TEAR_DOWN` does not assert the ISP network-on-chip reset. On a
  VisionFive 2 the hart stalled at the write that asserts it, and only a watchdog reset recovered
  the board (one run). The plan as it now stands, which gates that port's clock and leaves its
  reset released, ran once on a VisionFive 2, and the ISP system bring-up after it passed. Do not
  assert that reset yourself.
- One board, a VisionFive 2, has run the PMIC bus plan, at the 49.5 megahertz (MHz) input clock
  `inter_integrated_circuit_5_clock_hertz` gives there. The crate makes no claim about any
  other board.
- The rate tree's parents and widths come from the Linux and FreeBSD drivers. One computed rate has
  been compared with a measured one (`pwm_apb`); a run comparing at least three is still owed.
- `clock_hertz` refuses a zero divider field (`RateError::ZeroDivider`) until a board run writes a
  zero divider to one clock and measures it. The other drivers answer 0 for one, and the
  hardware's own reading is not measured.
- `clock_hertz` refuses `uart3_core`, `uart4_core` and `uart5_core` (SYS clocks 152, 154 and 156,
  `RateError::DividerFormatUnsettled`), the clocks a UART driver needs for its baud rate. The
  sources disagree on their divider. The manual gives a 24-bit field with a reset value of 2,560.
  The vendor U-Boot reads 8 bits at bit 8 (2,560 divides by 10), Linux reads the whole field (2,560
  divides by 2,560), and FreeBSD has no divider. One board run measured about 51.6 MHz at the reset
  value, from a 594 MHz parent: far from divide by 2,560, and 13% under divide by 10. The gap is
  unexplained, so the refusal stands.
- `Step`, `Error`, `DeviceSpecifier`, `ResetBit`, `ResetBitPhysicalAddresses` and `WindowSpelling` are
  `#[non_exhaustive]`, so a later release can add a step kind, an error, a domain or a field without
  a breaking change. Match a `Step`, an `Error` or a `DeviceSpecifier` with a wildcard arm.
- The `gmac1`, audio converter and DMA engine plans have not run on a board.
- The reset `SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS` also resets the crypto
  engine and the direct memory access (DMA) engine, and the TRNG's two clocks feed them too.
  `ENTROPY_TEAR_DOWN` is safe only for a caller that owns every device on those lines, or has
  stopped them.
- Some items describe one board and not the chip: the PMIC bus plan and the I2C5 clock chain follow
  the VisionFive 2's `AXP15060` wiring.
- Each device's plan is this crate's constant, never the device tree's `clocks` and `resets`; a
  board whose tree wires a device differently gets the constant plan.
- The crate has no built-in Ethernet transmit parent: the `gmac0` and `gmac1` rows carry no parent
  step. The caller states each port's parent in `EthernetTransmitParents`, and a port with none
  stated answers `Error::NoTransmitParent`. `TransmitParent::ReducedMediaIndependentInterfaceRtx`
  and `Gmac1TransmitParent::ReducedMediaIndependentInterfaceRtx` are the VisionFive 2 v1.3B
  board's choices; `gmac0_transmit_parent` and `gmac1_transmit_parent` read a tree's assignment.
- `Device::set_rate` reads a PLL2 pre-divider of zero as 1, as the rate chain does, and does not
  refuse it; `Rate::parent_hertz` then assumes a divider of 1.
- `Device::set_rate` reports the divider the clock word reads back after its stores; `Ok` does not
  say the divider took, and a window that drops writes can answer a rate above the request. The
  caller compares `Rate::hertz` with the request.
- `Device::bring_up` writes a clock's parent and does not read it back, so `Ok(Counts)` does not
  say that the parent took.
- Rates are bare `u64` hertz with no typed adapter.
- A caller's own domain, from `Domain::new`, has offsets and no addresses: only this crate makes a
  `RegisterWindow`, and only for the five domains it describes. `Domain::new` with one of the
  crate's own marker types takes the caller's word for the offsets and counts.
- No plan turns on the ISP or VOUT power domain, which the PMU (power management unit) controls. A
  caller does that first, as each domain constant's documentation describes.
- The Kani harness `a_transmit_parent_from_the_tree_is_one_of_the_clocks_two_inputs` peaks near
  14.5 gigabytes of memory, close to the 16 gigabytes a hosted runner has. A larger plan or a newer
  solver could push it past that, and the run would fail out of memory rather than on a proof.

## How it differs from the Linux, OpenBSD and NetBSD drivers

No crate on crates.io describes the JH7110's clock and reset registers, so this section names no
crate peer. A reader otherwise has the three kernel drivers, the vendor's manual, or a bare volatile
write. [`docs/how-it-differs.md`](docs/how-it-differs.md) gives the comparison, last read on 2026-12-23;
[`docs/compared-crates.toml`](https://github.com/partsfoundry/jh7110_clock_and_reset/blob/main/docs/compared-crates.toml)
holds the dates.

## Minimum Rust version

Rust 1.88.

## License

MIT OR Apache-2.0, at your option: see `LICENSE-MIT` and `LICENSE-APACHE`.

The two device-tree binding headers under `bindings/` are not this crate's work. They are the
upstream Linux headers, licensed `GPL-2.0 OR MIT`, and this package ships them under their MIT
option. Each keeps its own `SPDX-License-Identifier` and copyright lines; `bindings/README.md` names
the commit they come from.
