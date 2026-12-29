# How it differs from other crates and the Linux, OpenBSD and NetBSD drivers

These crates on crates.io give access to the JH7110's clock and reset registers, or build on that
access:

- [`jh71xx-pac`](https://crates.io/crates/jh71xx-pac) 0.11.1 is a peripheral access crate,
  generated from a register description of the chip. It has typed registers and fields for the
  clocks and resets of all five domains: system (SYS), System-Top-Group (STG), always-on (AON),
  image signal processor (ISP) and video output (VOUT). It performs the volatile reads and writes,
  and leaves the order of them to its caller.
- [`jh7110-vf2-13b-pac`](https://crates.io/crates/jh7110-vf2-13b-pac) 0.2.0 and
  [`jh7110-vf2-12a-pac`](https://crates.io/crates/jh7110-vf2-12a-pac) 0.2.0 do the same for one
  VisionFive 2 board revision each. They cover SYS, STG and AON, and have no ISP or VOUT clock and
  reset registers.
- [`jh71xx-hal`](https://crates.io/crates/jh71xx-hal) 0.7.2 is a hardware abstraction layer over
  `jh71xx-pac`. It selects the parent of six clocks, gates two, restarts one, sets the three
  phase-locked loops and sequences the memory controller's resets. Its STG, ISP and VOUT clock
  types are placeholders that only hold the registers.

None of the four has a bring-up plan for the devices in this crate's table, works out a clock's rate
from its register words, or turns a device tree's clock and reset properties into steps. This crate
does those three things and has no register access of its own: you supply the volatile reads and
writes, and a peripheral access crate is one way to do that. The license of all four is GPL-3.0-only;
this crate's is MIT OR Apache-2.0.

Linux 7.4 registers the same words with its clock and reset frameworks, one provider per
domain. OpenBSD's `stfclock.c` at `67bfa48` sets the bit and returns. NetBSD's [`jh7110_clkc.c`](https://github.com/NetBSD/src/blob/9a62250b4c30ec850d171e8ebbdd8e605c902e13/sys/arch/riscv/starfive/jh7110_clkc.c)
at `9a62250` reads the status back, by a count. Each leaves a device's clock and reset order to its
driver, and hands over a rate as a bare number. This crate keeps the order in a plan you can read
before it runs, reads each clock word back, and answers each refusal as a typed error. The read
dates are 2026-12-29 for the four crates, 2026-12-23 for Linux 7.4 and 2026-12-15 for OpenBSD and
NetBSD; [`docs/compared-crates.toml`](https://github.com/partsfoundry/jh7110_clock_and_reset/blob/main/docs/compared-crates.toml)
holds the dates.

The crate also holds an eight-device table keyed by the register base a node gives.
`Device::at` turns that base into the device, and the device's methods touch that device's clocks
and resets alone across the three windows. It carries the order as well, clocks before resets, so
no driver repeats it. Rates are bare `u64` hertz with no typed adapter.
