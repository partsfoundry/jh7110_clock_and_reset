# jh7110_clock_and_reset

[![check](https://github.com/partsfoundry/jh7110_clock_and_reset/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/partsfoundry/jh7110_clock_and_reset/actions/workflows/ci.yml?query=branch%3Amain)
[![proofs](https://github.com/partsfoundry/jh7110_clock_and_reset/actions/workflows/proofs.yml/badge.svg?branch=main)](https://github.com/partsfoundry/jh7110_clock_and_reset/actions/workflows/proofs.yml?query=branch%3Amain)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/partsfoundry/jh7110_clock_and_reset#license)
[![minimum Rust version](https://img.shields.io/badge/rust-1.88%2B-blue.svg)](https://github.com/partsfoundry/jh7110_clock_and_reset/blob/main/Cargo.toml)

The logic of the clock and reset generator in the StarFive JH7110, the RISC-V system-on-chip of the
VisionFive 2. It holds the register offsets and bit fields of the STG (System-Top-Group), `AON`
(always-on) and SYS (system) domains, and what each of the chip's two device trees calls the
controllers. It holds the bring-up plans that the TRNG (true random number generator), the Ethernet
controller, both Secure Digital (SD) and MultiMediaCard (MMC) controllers and the I2C bus of the
PMIC (power management integrated circuit) need. It also holds the Ethernet transmit clock's parent
as a tree assigns it, and the I2C input-clock arithmetic. It never touches a register: you map
the window and do the volatile stores, and this crate says which word, which bit and in what order.
It is `no_std`, depends on nothing, and its tests run on the host.

## EXAMPLES

```rust
fn main() -> Result<(), &'static str> {
    use jh7110_clock_and_reset::{
        is_deasserted, ClockId, ClockWord, PhysicalRegion, ResetId, Step, ENTROPY_BRING_UP,
        SYSTEM_TOP_GROUP, SYSTEM_TOP_GROUP_WINDOW,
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
        .reset_bit_physical_address(&location, ResetId::new(3))
        .ok_or("reset 3 is inside the window")?;
    assert_eq!((reset.assert_physical_address, reset.status_physical_address), (0x1023_0074, 0x1023_0078));
    assert!(is_deasserted(0b1000, reset.mask));

    // Walk the plan against a fake register file: a map from address to word.
    let mut registers: HashMap<u64, u32> = HashMap::new();
    for step in ENTROPY_BRING_UP.steps() {
        match *step {
            Step::EnableClock(clock) => {
                let address = SYSTEM_TOP_GROUP
                    .clock_physical_address(&location, clock)
                    .ok_or("the clock is inside the window")?;
                let word = ClockWord::from_bits(registers.get(&address).copied().unwrap_or(0));
                registers.insert(address, word.with_enable(true).to_bits());
            }
            Step::DeassertReset(id) => {
                let r = SYSTEM_TOP_GROUP
                    .reset_bit_physical_address(&location, id)
                    .ok_or("the reset is inside the window")?;
                *registers.entry(r.assert_physical_address).or_insert(0) &= !r.mask;
                // The hardware answers by setting the status bit, which a real driver polls for.
                registers.insert(r.status_physical_address, r.mask);
                assert!(is_deasserted(registers[&r.status_physical_address], r.mask));
            }
            _ => return Err("a step this walk does not take"),
        }
    }
    assert_eq!(registers[&0x1023_003c], 1 << 31);
    Ok(())
}
```

Walk a plan in order. For `EnableClock(i)` read the word at `domain.clock_physical_address(&location, i)` as
a `ClockWord` and write back `with_enable(true)`. For `SelectParent` write back `with_parent`. For
`DeassertReset(id)` clear the bit at `reset_bit_physical_address(&location, id).assert_physical_address`, then poll
`status_physical_address` until `is_deasserted`. Both answer `None` for a word that is not whole inside the
window. `clock_offset` and `reset_bit` give the same words as offsets, for a caller that holds
the window by a handle and not by an address. Each refusal is an `Error` that names its cause.

Each domain is a type: `System`, `SystemTopGroup` and `AlwaysOn`. A clock is a `ClockId<D>`, a
reset a `ResetId<D>`, a step a `Step<D>`, a plan a `Plan<D>`, a window a
`RegisterWindow<D>` and where it is a `WindowLocation<D>`. The compiler refuses an STG clock
handed to the SYS domain's `clock_offset`, and the SYS window's location handed to the STG domain's
`clock_physical_address`. It also refuses a reset where a step wants a clock. The
Ethernet controller spans the SYS and `AON` domains, so its plan is `Gmac0BringUp`.
Its `steps()` yields each step in walk order, tagged with its domain, and `with_transmit_parent`
adds the board's transmit parent. OpenBSD pairs a
provider with an index at run time. `clock_enable_cells` in [`ofw_clock.c`][openbsd-ofw-clock] finds
the provider, and [`stfclock.c`][openbsd-stfclock] switches on the index. This crate carries the
domain as a type parameter instead.

[openbsd-ofw-clock]: https://github.com/openbsd/src/blob/67bfa48e18f3f4f81c6fac4fde6b56b5a5ffc2c1/sys/dev/ofw/ofw_clock.c
[openbsd-stfclock]: https://github.com/openbsd/src/blob/67bfa48e18f3f4f81c6fac4fde6b56b5a5ffc2c1/sys/arch/riscv64/dev/stfclock.c

## What is proven

Fifteen Kani harnesses (`cargo kani`, stock Kani) prove, each with a falsification patch under
`falsifications/` that makes it fail at its own assertion:

- `ClockWord::with_parent` changes only the clock parent field and `ClockWord::with_divider` only
  the divider field, so every other bit of the word keeps its value. Each setter refuses a value too
  wide for its field rather than cut it to its low bits.
- For every domain and every index, `clock_offset` and `reset_bit` answer `None` past the domain's
  counts. Otherwise they answer a word-aligned offset inside the domain, a reset mask of exactly one
  bit, and assert and status words the same distance from their first words.
- For every domain, every index and a window at any base of any size, `clock_physical_address` and
  `reset_bit_physical_address` answer the base plus those offsets. They do so exactly when each word is whole
  inside the window, below the end of the 64-bit address space and word-aligned, and answer `None`
  otherwise.
- Every fixed plan holds only ids in its domain, enables every clock before it releases any reset,
  and picks a clock's parent before enabling that clock. The fixed plans are the TRNG's, the PMIC
  bus's, both SD/MMC slots' and the PCI (Peripheral Component Interconnect) Express ports'.
- The Ethernet controller's plan, in the order `Gmac0BringUp::steps` exports, takes its three SYS
  clocks first and its always-on steps after. It holds to the same rules in each domain, with no
  transmit parent and with either of the two.
- A transmit parent read from a tree's `assigned-clocks` and `assigned-clock-parents` selects one of
  the Ethernet transmit clock's two inputs and no other clock. Placed in `Gmac0BringUp` by
  `with_transmit_parent`, it keeps that plan's order and picks the parent while the clock is still off.
- `DeviceSpecifiers` over a SYS controller's specifiers, up to two clocks and one reset, yields only
  steps with in-bounds ids or specifiers it makes no step of, and every clock ahead of every reset.
  Which id each step carries, and which specifiers become `Other`, host tests check. Whole
  properties yield one item per specifier. A property cut short yields its whole specifiers, then
  one error, then nothing. The host tests, not Kani, check that `validate` answers that same error:
  its loop over a symbolic length ran past the queue's time limit.
- For a `clocks` property of a SYS controller, the walk refuses one that is not a whole number of
  specifiers, naming its length, and a SYS provider whose `#clock-cells` is absent or anything but
  one cell, naming its phandle. Host tests cover the other providers and `resets`.
- `is_deasserted`, `ClockWord::is_enabled` and `ClockWord::divider` read exactly the bit or field
  their definition names, for every word.

Each harness has a falsification record at
`falsifications/<module.path>.<harness>.patch`, and "Running one falsification patch" below shows
how to apply one and watch its harness fail.

Not proved: that a plan's order is the one the silicon needs, which only a board shows. The proofs
also leave out the walk when the lookup names another provider or fails, walks of more than
three specifiers, the vendor tree's numbering, and the rate chain and the SD divider
arithmetic. The host tests cover those cases by example. They also pin every offset against both
the upstream device-tree bindings' and the vendor U-Boot's numbering, the order of each plan, the rate chain and each
refusal.

## The two device trees

The upstream device tree names one controller node per domain (`starfive,jh7110-stgcrg`, `-aoncrg`,
`-syscrg`). The vendor U-Boot tree a VisionFive 2 boots with names one clock node
(`starfive,jh7110-clkgen`) and one reset node (`starfive,jh7110-reset`), each carrying several
windows told apart by `reg-names`. `SYSTEM_TOP_GROUP_WINDOW`, `ALWAYS_ON_WINDOW` and `SYSTEM_WINDOW`
list those spellings in the order to try them. Find the first node carrying one, and hand its `reg`
entries (as `PhysicalRegion`s) and `reg-names` to `RegisterWindow::locate`, which picks the window
by name, never by position, and refuses a node it cannot pick from. It takes only the window's own
spellings, so the location it answers is one of that window's domain. It cannot tell that the
entries came from the node the spelling matched. A tree that names none,
or a refused node, gets `RegisterWindow::fallback`, the address both trees agree on, with
`is_from_tree()` false. Do not store through a fallback on a machine your tree does not name as a
JH7110.

`DeviceSpecifiers` walks a node's `clocks` and then its `resets` (a `DeviceProperties`, built by `DeviceProperties::new().with_clocks(c).with_resets(r)`) in place,
calling back for each phandle's `#clock-cells`, `#reset-cells` and `compatible`. Each item is a
`Result`: a typed step of one domain, or `DeviceSpecifier::Other` with the phandle and raw cells of
a specifier this crate makes no step of. Such a specifier names another provider, or an id past the
domain's bounds, such as the vendor tree's virtual clock 298.
`DeviceSpecifier` is `#[non_exhaustive]`, and a catch-all arm must refuse, as for an `Other` the
caller does not know. The vendor tree numbers its clocks and resets across the
three domains in one list, and the walk splits them. It refuses a property that is not whole
specifiers, and a JH7110 provider of other than one cell. Nobody could read the rest of that list,
so after an error it yields nothing.

A step read from a tree is what the node names, not a known gate. Every number inside a domain's
counts becomes an enable or a release, whether or not its word has a gate. The upstream `gmac0`
node names `JH7110_AONCLK_GMAC0_TX_INV` (6), whose word has no gate. It names neither the transmit
gate (5) nor the parent of `gtxc` (108). OpenBSD's `stfclock_enable_jh7110_aon` turns 6 into 5 and
passes over every number that is not a gate it knows ([`stfclock.c`][openbsd-stfclock]). For
`gmac0`, walk `Gmac0BringUp` instead of the node.

Validate first, then walk and act: `validate()` walks a clone to the end and answers the first
error, so a malformed fifth specifier is refused before the first four have touched a register. The
pattern assumes the lookup answers the same on both walks. The walk copies nothing and has no
capacity, so a node with nine steps (a PCI Express port) is read whole. OpenBSD acts during its
walk: `clock_enable_all` and `reset_deassert_all` (in `ofw_clock.h`) pass index -1 to
`clock_enable_idx` and `reset_deassert_idx` of [`ofw_clock.c`][openbsd-ofw-clock], which act on each
entry as they read it. OpenBSD's `clock_next_clock` also reads an absent `#clock-cells` as zero
cells, where this walk refuses it. Here the crate only reads. The driver touches the registers.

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

The crate has no features and no dependencies, so a plain `cargo test` runs every unit test and
doctest, this README's example among them. The three bare-metal builds are the ones CI runs.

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

The fifteen harnesses take 3 to 5 minutes and peak near 900 megabytes of memory, as
`/usr/bin/time -v cargo kani` (Linux only; macOS has no `-v`) measured on two x86_64 hosts. Three
harnesses take almost all of that time, the two that build plans from device-tree specifiers and
the transmit parent harness; each other harness takes under a second. To run one harness, give its
full path, because `--exact` refuses a bare name:

```sh
cargo kani --harness verification::a_clock_offset_is_one_of_the_domains_own_words --exact
```

A passing run prints lines that look alarming and mean nothing. Two are warnings: `use of an
unstable feature` for `register_tool`, and `Found the following unsupported constructs`. Some
checks read `Status: UNREACHABLE`, and some read `internal error: entered unreachable code` with
`Status: SUCCESS`. Many `aborting path on assume(false)` lines are paths Kani discards on
purpose. The answer is the last line, `Complete - 15 successfully verified harnesses, 0
failures, 15 total.`, and `cargo kani` exits 0.

### Running one falsification patch

Each file in `falsifications/` applies a small defect that turns its harness red. The patches need
a git checkout. Apply one from the top directory, confirm the proof fails, then revert it before
the next:

```sh
git apply -p1 falsifications/verification.a_clock_offset_is_one_of_the_domains_own_words.patch
cargo kani --harness verification::a_clock_offset_is_one_of_the_domains_own_words --exact
git checkout -- src
```

The failing run prints `Failed Checks: assertion failed: index < domain.clocks` and
`VERIFICATION:- FAILED`. It ends with `Complete - 0 successfully verified harnesses, 1 failures, 1
total.`, and `cargo kani` exits 1. Each patch's opening lines name the assertion it expects to
fail; the transmit parent patch fails inside `transmit_parent_is_an_input`, the helper its harness
calls.

### Checking the minimum Rust version

```sh
rustup toolchain install 1.88 --profile minimal
rustup target add --toolchain 1.88 riscv64imac-unknown-none-elf aarch64-unknown-none-softfloat x86_64-unknown-none
cargo +1.88 test
cargo +1.88 build --lib --target riscv64imac-unknown-none-elf
```

Repeat the last line for the other two targets. The proofs use Kani's own toolchain, not this one.

## Using it

The project has not published this crate, and publishing is on hold. Depend on it by git, pinned
to a commit of this repository and never to a branch:

```toml
[dependencies]
jh7110_clock_and_reset = { git = "https://github.com/partsfoundry/jh7110_clock_and_reset", rev = "<full commit hash>" }
```

A pre-release tag, `v0.1.0-pre.2` for one, names a commit that carries its version; `tag = "v0.1.0-pre.2"` may stand in for `rev`.

## BUGS

- One board, a VisionFive 2, has run the PMIC bus plan, at the 49.5 megahertz (MHz) input clock
  `inter_integrated_circuit_5_clock_hertz` gives there. The crate makes no claim about any
  other board.
- `Step`, `Error`, `DeviceSpecifier`, `ResetBit`, `ResetBitPhysicalAddress` and `WindowSpelling` are
  `#[non_exhaustive]`, so a later release can add a step kind, an error, a domain or a field without
  a breaking change. Match a `Step`, an `Error` or a `DeviceSpecifier` with a wildcard arm.
- The names `TransmitParent`, `ReducedMediaIndependentInterfaceRtx` and `GigabitTransmit` are
  provisional.
- The reset `SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS` also resets the direct
  memory access (DMA) engine, so the crate offers no assert.
- Some items describe one board and not the chip: the PMIC bus plan and the I2C5 clock chain follow
  the VisionFive 2's `AXP15060` wiring.
- `GMAC0_TRANSMIT_PARENT_REDUCED_MEDIA_INDEPENDENT_INTERFACE_RTX` is the VisionFive 2
  v1.3B board's choice of Ethernet transmit clock parent. The chip's own plan holds no parent
  step, and `gmac0_transmit_parent` reads the parent from a tree's assignment instead.
- A caller's own domain, from `Domain::new`, has offsets and no addresses: only this crate makes a
  `RegisterWindow`, and only for the three domains it describes. `Domain::new` with one of the
  crate's own marker types takes the caller's word for the offsets and counts.
- The crate describes only the STG, `AON` and SYS domains, each only as far as a device needed it.

## Minimum Rust version

Rust 1.88.

## License

MIT OR Apache-2.0, at your option: see `LICENSE-MIT` and `LICENSE-APACHE`.
