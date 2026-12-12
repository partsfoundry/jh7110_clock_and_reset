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
each of the chip's two device trees calls the controllers. It holds the bring-up plans that the TRNG
(true random number generator), the Ethernet controller, both Secure Digital (SD) and MultiMediaCard
(MMC) controllers and the I2C bus of the PMIC (power management integrated circuit) need, and each
of those devices has a teardown plan too. It holds the bring-up plans a MIPI (mobile industry
processor interface) camera serial interface 2 receiver and the DC8200 display controller need. The
crate also holds the Ethernet transmit clock's parent as a tree assigns it, and a rate tree for every
clock of the SYS, STG and always-on domains. It carries a plan out in one call, in either direction,
and waits for each reset within a bound you give. It never maps a register: you map the window and implement
`RegisterAccess` with volatile accesses, and the walk says which word, which bit and in what order.
It is `no_std`, depends on nothing, and its tests run on the host.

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
`examples/entropy_bring_up.rs` prints each access of the TRNG's walk.

`tear_down` is the other direction. It takes a `TearDownPlan`, a type of its own, so a plan of the
wrong direction does not compile. `DisableClock` clears bit 31 and reads the word back. `AssertReset`
sets the line's bit and waits for the status word to read asserted. A teardown that stops answers a
`TearDownError`, which names the step as `BringUpError` does. Each device has a teardown plan
that reverses its bring-up, asserting every reset before it gates a clock: `ENTROPY_TEAR_DOWN`,
`POWER_MANAGEMENT_CHIP_BUS_TEAR_DOWN`, `SD_IO_TEAR_DOWN`, `PCI_EXPRESS_SYSTEM_TOP_GROUP_TEAR_DOWN`
and `GMAC0_TEAR_DOWN`. `tear_down_gmac0` walks the Ethernet controller's across both windows. No plan
turns off `PCI_EXPRESS_SYSTEM_BRING_UP`'s bus, which every STG device shares.

A caller that holds the window by address and walks by hand uses `clock_physical_address` and
`reset_bit_physical_addresses`, which answer `None` for a word that is not whole inside the window.
`clock_offset` and `reset_bit` give the same words as offsets.

NetBSD's `jh7110_clkc_reset_set` in [`jh7110_clkc.c`][netbsd-jh7110-clkc] is the one BSD driver
that waits for a reset, by a count of status reads, and `maximum_status_reads` is that count. OpenBSD's
[`stfclock.c`][openbsd-stfclock] sets the bits and returns, and leaves the order to each driver.
Here the order is the plan's, and the walk reads each clock word back, which neither does.

Each domain is a type: `System`, `SystemTopGroup`, `AlwaysOn`, `ImageSignalProcessor` and
`VideoOutput`. A clock is a `ClockId<D>`, a reset a `ResetId<D>`, a step a `Step<D>`, a plan a
`Plan<D>`, a window a `RegisterWindow<D>` and where it is a `WindowLocation<D>`. The compiler
refuses an STG clock handed to the SYS domain's `clock_offset`, and the SYS window's location
handed to the STG domain's `clock_physical_address`. It also refuses a reset where a step wants a
clock. The
Ethernet controller spans the SYS and `AON` domains, so its plan is `Gmac0BringUp`.
Its `steps()` yields each step in walk order, tagged with its domain, and `with_transmit_parent`
adds the board's transmit parent. OpenBSD pairs a
provider with an index at run time. `clock_enable_cells` in [`ofw_clock.c`][openbsd-ofw-clock] finds
the provider, and [`stfclock.c`][openbsd-stfclock] switches on the index. This crate carries the
domain as a type parameter instead.

[openbsd-ofw-clock]: https://github.com/openbsd/src/blob/67bfa48e18f3f4f81c6fac4fde6b56b5a5ffc2c1/sys/dev/ofw/ofw_clock.c
[openbsd-stfclock]: https://github.com/openbsd/src/blob/67bfa48e18f3f4f81c6fac4fde6b56b5a5ffc2c1/sys/arch/riscv64/dev/stfclock.c
[netbsd-jh7110-clkc]: https://github.com/NetBSD/src/blob/9a62250b4c30ec850d171e8ebbdd8e605c902e13/sys/arch/riscv/starfive/jh7110_clkc.c

## What is proven

Kani harnesses (`cargo kani`, stock Kani) prove, each with a falsification patch under
`falsifications/` that makes it fail at its own assertion, that:

- every setter changes only its own field, and every offset, mask and physical address stays inside
  its domain and window;
- every fixed bring-up plan and teardown plan, in all five domains, holds only ids of its domain. A bring-up enables every
  clock before it releases a reset, and a teardown asserts every reset before it gates a clock;
- the walks write in the order a plan names, write only the bits a step names, stop at the first
  refusal, and read a reset's status no more than the bound;
- `clock_hertz` always answers with a rate or a refusal, and refuses a zero divider field.

[`docs/proofs.md`](docs/proofs.md) lists each property and its limits.

Each harness has a falsification record at `falsifications/<module.path>.<harness>.patch`;
"Running one falsification patch" below shows how to watch one fail.

Not proved: that a plan's order is the one the silicon needs, which only a board shows. The proofs
also leave out the walk when the lookup names another provider or fails, walks of more than three
specifiers, the vendor tree's numbering, the SD divider arithmetic and the rate tree's values on
silicon. Of the rate chains, the proofs cover only `axi_cfg0`'s and the clock numbers past each
table. The host tests cover those cases by example, and one walks every clock in every table to a
source. They also pin every offset against the numbering of both the upstream device-tree bindings
and the vendor U-Boot, the order of each plan and each refusal.

## The two device trees

The upstream device tree names one controller node per domain (`starfive,jh7110-stgcrg`, `-aoncrg`,
`-syscrg`, `-ispcrg`, `-voutcrg`). The vendor U-Boot tree a VisionFive 2 boots with names one clock
node (`starfive,jh7110-clkgen`), one clock node for each of ISP and VOUT (`starfive,jh7110-clk-isp`,
`-clk-vout`) and one reset node (`starfive,jh7110-reset`), each carrying the windows its `reg-names`
tells apart. `SYSTEM_TOP_GROUP_WINDOW`, `ALWAYS_ON_WINDOW`, `SYSTEM_WINDOW`,
`IMAGE_SIGNAL_PROCESSOR_WINDOW` and `VIDEO_OUTPUT_WINDOW` list those spellings in the order to try
them. Find the first node carrying one, and hand its `reg`
entries (as `PhysicalRegion`s) and `reg-names` to `RegisterWindow::locate`, which picks the window
by name, never by position, and refuses a node it cannot pick from. It takes only the window's own
spellings, so the location it answers is one of that window's domain, but it cannot tell that the
entries came from the node the spelling matched. A tree that names none, or a refused node, gets `RegisterWindow::fallback`, the address both trees agree on, with
`is_from_tree()` false. Do not store through a fallback on a machine your tree does not name as a
JH7110.

`DeviceSpecifiers` walks a node's `clocks` and then its `resets` (a `DeviceProperties`, built by `DeviceProperties::new().with_clocks(c).with_resets(r)`) in place,
calling back for each phandle's `#clock-cells`, `#reset-cells` and `compatible`. Each item is a
`Result`: a typed step of one domain, or `DeviceSpecifier::Other` with the pointer handle (`phandle`) and raw cells of
a specifier this crate makes no step of. Such a specifier names another provider, or an id past the
domain's bounds, such as the vendor tree's virtual clock 298.
`DeviceSpecifier` is `#[non_exhaustive]`, and a catch-all arm must refuse, as for an `Other` the
caller does not know. The vendor tree numbers its SYS, STG and `AON` clocks and all five domains'
resets in one list, and the walk splits the three domains it reads. An ISP or VOUT specifier is
`Other`: read those domains through their own plans. It refuses a property that is not whole
specifiers, and a JH7110 provider of other than one cell, and then yields nothing, since the rest of
that list is unreadable.

A step read from a tree is what the node names, not a known gate. Every number inside a domain's
counts becomes an enable or a release, whether or not its word has a gate. The upstream `gmac0`
node names `JH7110_AONCLK_GMAC0_TX_INV` (6), whose word has no gate. It names neither the transmit
gate (5) nor the parent of `gtxc` (108). OpenBSD's `stfclock_enable_jh7110_aon` turns 6 into 5 and
passes over every number that is not a gate it knows ([`stfclock.c`][openbsd-stfclock]). For
`gmac0`, walk `Gmac0BringUp` instead of the node.

Validate first, then walk and act: `validate()` walks a clone to the end and answers the first
error, so a malformed fifth specifier is refused before the first four have touched a register. The
pattern assumes the lookup answers the same on both walks. The walk copies nothing and has no
capacity, so a node with nine steps (a Peripheral Component Interconnect (PCI) Express port) is read whole. OpenBSD acts during its
walk: `clock_enable_all` and `reset_deassert_all` (in `ofw_clock.h`) pass index -1 to
`clock_enable_idx` and `reset_deassert_idx` of [`ofw_clock.c`][openbsd-ofw-clock], which act on each
entry as they read it. OpenBSD's `clock_next_clock` also reads an absent `#clock-cells` as zero
cells, where this walk refuses it. `bring_up_specifiers` acts as OpenBSD does, one specifier at a
time, so call `validate()` first. It refuses a specifier it makes no step of.

## Every clock and reset in the bindings

The three domains' 233 clocks and 157 resets are public constants: `SYSTEM_CLOCK_CPU_ROOT` is
`JH7110_SYSCLK_CPU_ROOT` (0), `SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS` is
`JH7110_STGRST_SEC_AHB` (3), and so on. Each name spells the binding's identifier out, and each
constant carries that identifier in `#[doc(alias)]`, so a reader with the header, a device tree or
a BSD driver in hand can search for the spelling it uses. The `names` module lists the expansions
and the components no cited source expands. Each constant is typed by its domain, so a clock of
one domain does not compile where another domain's belongs. A plan names the clock it means
and not a number the type system cannot check.

`bindings/` holds the two upstream headers, and a test checks every constant's number against them,
so a drifting number fails the build.

## Build, test and prove

You need `git`, a Rust toolchain installed with [rustup](https://rustup.rs) at or above the
minimum version at the foot of this page, and a C linker (`cc`), which Rust uses to link the host
tests. Get the source and build from its top directory:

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

The crate has no features or dependencies, so a plain `cargo test` runs every unit test and
doctest. CI runs the three bare-metal builds.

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

The harnesses take about half an hour and peak near 14.5 gigabytes of memory, as
`/usr/bin/time -v cargo kani` (Linux only) measured on an x86_64 host. The
transmit parent harness alone takes about 13 minutes and sets that peak, so run it on a machine
with 16 gigabytes or more. The harness for the order of the GMAC0 (gigabit media access
controller 0) bring-up takes about 4 minutes, and each walk harness from 8 seconds to 2.5
minutes; each other harness takes under half a minute. To run one harness, give its full path,
because `--exact` refuses a bare name:

```sh
cargo kani --harness verification::a_clock_offset_is_one_of_the_domains_own_words --exact
```

A passing run prints alarming lines that mean nothing. Two are warnings: `use of an unstable
feature` for `register_tool`, and `Found the following unsupported constructs`. Some checks read
`Status: UNREACHABLE`, and some read `internal error: entered unreachable code` with
`Status: SUCCESS`. Many `aborting path on assume(false)` lines are paths Kani discards on purpose.
The answer is the last line, `Complete - 28 successfully verified harnesses, 0
failures, 28 total.`, and `cargo kani` exits 0.

### Running one falsification patch

Each file in `falsifications/` applies a small defect that turns its harness red. The patches need
a git checkout. Apply one from the top directory, confirm the proof fails, then revert it before
the next:

```sh
git apply -p1 falsifications/verification.a_clock_offset_is_one_of_the_domains_own_words.patch
cargo kani --harness verification::a_clock_offset_is_one_of_the_domains_own_words --exact
git checkout -- src
```

The failing run prints `Failed Checks: assertion failed: index < domain.clock_count` and
`VERIFICATION:- FAILED`. It ends with `Complete - 0 successfully verified harnesses, 1 failures, 1
total.`, and `cargo kani` exits 1. Each patch's opening lines name the assertion it expects to
fail; the transmit parent patch fails inside `transmit_parent_is_an_input`, its harness's helper.

### Checking the minimum Rust version

```sh
rustup toolchain install 1.88 --profile minimal
rustup target add --toolchain 1.88 riscv64imac-unknown-none-elf aarch64-unknown-none-softfloat x86_64-unknown-none
cargo +1.88 test
cargo +1.88 build --lib --target riscv64imac-unknown-none-elf
```

Repeat the last line for the other two targets. The proofs use Kani's own toolchain, not this one.

## Using it

Add the crate to a project:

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
speaks such a trait writes a small adapter over the public pieces: `clock_offset`, `reset_bit`, a
`RegisterAccess` of its own, and `bring_up`.

The reasons are demand and weight:

- embedded-hal 1.0 defines no clock or reset trait, so there is nothing there to implement.
- The Rust traits that exist belong to one framework family. `rdif-clk` 0.5 and `rdif-reset` 0.2
  have five and two dependents on crates.io (2026-12-12), all in the rcore-os tgoskits family, and
  no user of this crate has asked for either.
- Every `rdif` crate brings `alloc` and `rdif-base`, which pulls in `async-trait` (a procedural
  macro), `paste`, `as-any`, `thiserror` and `rdif-def`. That cost does not belong in the default
  graph of a `no_std` register crate, nor behind a feature, which still puts the dependencies in
  every user's lockfile.
- The traits would not stop an adapter: `rdif-clk` and `rdif-reset` let a provider refuse an id
  (`KError::InvalidArg`, `ResetError::Unsupported`), so an adapter answers what this crate
  computes and refuses the rest. Nothing in the crate is missing; a driver that wants an adapter
  is.
- FreeBSD's `clknode` and `hwreset` and Linux's common clock and reset frameworks are C interfaces
  to a kernel's own provider registry, not Rust traits.

An adapter belongs in a separate crate, written when a driver outside this one wants it.

## Hardware evidence

Version 0.1.0-pre.5 (tag `v0.1.0-pre.5`, commit `bef6a0c`) has run on a VisionFive 2 (JH7110). The
TRNG's clocks 15 and 16 were gated and its reset 3 held asserted. `bring_up` of `ENTROPY_BRING_UP`
over the STG window then answered `BringUp { steps_taken: 3, was_already_up: false }`. Both clock
words read `0x80000000` after the walk, the reset's status bit read released, and the TRNG then
gave 32 bytes.

## BUGS

- One plan has run with the walk on a board: the TRNG's, at the commit above. No other plan, and
  no other commit, has. The walk's order is the plan's, and only a board shows that the silicon
  needs it. Neither imaging plan (`MIPI_CAMERA_SERIAL_INTERFACE_RECEIVER_BRING_UP` or `DISPLAY_CONTROLLER_BRING_UP`)
  has run on a board.
- One board, a VisionFive 2, has run the PMIC bus plan, at the 49.5 megahertz (MHz) input clock
  `inter_integrated_circuit_5_clock_hertz` gives there. The crate makes no claim about any
  other board.
- The rate tree has no board run of its own: its parents and widths come from the Linux and FreeBSD
  drivers, and a run comparing at least three computed rates with measured ones is still owed.
- `clock_hertz` refuses a zero divider field (`RateError::ZeroDivider`) until a board run writes a
  zero divider to one clock and measures it. The other drivers answer 0 for one, and the
  hardware's own reading is not measured.
- `clock_hertz` refuses `uart3_core`, `uart4_core` and `uart5_core` (SYS clocks 152, 154 and 156,
  `RateError::DividerFormatUnsettled`), the clocks a UART driver needs for its baud rate. The
  sources disagree on their divider. The manual gives a 24-bit field with a reset value of 2,560.
  The vendor U-Boot reads 8 bits at bit 8 (2,560 divides by 10), Linux reads the whole field (2,560
  divides by 2,560), and FreeBSD has no divider. A board run that measures the core rate at the
  reset value settles it.
- `Step`, `Error`, `DeviceSpecifier`, `ResetBit`, `ResetBitPhysicalAddresses` and `WindowSpelling` are
  `#[non_exhaustive]`, so a later release can add a step kind, an error, a domain or a field without
  a breaking change. Match a `Step`, an `Error` or a `DeviceSpecifier` with a wildcard arm.
- The reset `SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS` also resets the crypto
  engine and the direct memory access (DMA) engine, and the TRNG's two clocks feed them too.
  `ENTROPY_TEAR_DOWN` is safe only for a caller that owns every device on those lines, or has
  stopped them.
- Some items describe one board and not the chip: the PMIC bus plan and the I2C5 clock chain follow
  the VisionFive 2's `AXP15060` wiring.
- `TransmitParent::ReducedMediaIndependentInterfaceRtx` is the VisionFive 2
  v1.3B board's choice of Ethernet transmit clock parent. The chip's own plan holds no parent
  step, and `gmac0_transmit_parent` reads the parent from a tree's assignment instead.
- A caller's own domain, from `Domain::new`, has offsets and no addresses: only this crate makes a
  `RegisterWindow`, and only for the five domains it describes. `Domain::new` with one of the
  crate's own marker types takes the caller's word for the offsets and counts.
- The crate describes each domain only as far as a device needed it. `DeviceSpecifiers` reads
  three of the five; the ISP and VOUT domains are reached through their own plans.
- The PMU (power management unit) is not a clock or reset, so no plan turns on `JH7110_PD_ISP` or
  `JH7110_PD_VOUT`. A caller must do that before either domain's window answers; the domain
  constants say which bit and register.
- The Kani harness `a_transmit_parent_from_the_tree_is_one_of_the_clocks_two_inputs` peaks near
  14.5 gigabytes of memory, close to the 16 gigabytes a hosted runner has. A larger plan or a newer
  solver could push it past that, and the run would fail out of memory rather than on a proof.

## Minimum Rust version

Rust 1.88.

## License

MIT OR Apache-2.0, at your option: see `LICENSE-MIT` and `LICENSE-APACHE`.

The two device-tree binding headers under `bindings/` are not this crate's work. They are the
upstream Linux headers, licensed `GPL-2.0 OR MIT`, and this package ships them under their MIT
option. Each keeps its own `SPDX-License-Identifier` and copyright lines; `bindings/README.md` names
the commit they come from.
