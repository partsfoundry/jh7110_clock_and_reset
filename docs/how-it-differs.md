# How it differs from the Linux, OpenBSD and NetBSD drivers

No crate on crates.io describes the JH7110's clock and reset registers, so this section names no
crate peer. A reader otherwise has the three kernel drivers, the vendor's manual, or a bare volatile
write.

Linux 7.4 registers the same words with its clock and reset frameworks, one provider per
domain. OpenBSD's `stfclock.c` at `67bfa48` sets the bit and returns. NetBSD's [`jh7110_clkc.c`](https://github.com/NetBSD/src/blob/9a62250b4c30ec850d171e8ebbdd8e605c902e13/sys/arch/riscv/starfive/jh7110_clkc.c)
at `9a62250` reads the status back, by a count. Each leaves a device's clock and reset order to its
driver, and hands over a rate as a bare number. This crate keeps the order in a plan you can read
before it runs, reads each clock word back, and answers each refusal as a typed error. The read
dates are 2026-12-23 for Linux 7.4 and 2026-12-15 for OpenBSD and NetBSD; [`docs/compared-crates.toml`](https://github.com/partsfoundry/jh7110_clock_and_reset/blob/main/docs/compared-crates.toml)
holds the dates.

The crate also holds an eight-device table keyed by the register base a node gives.
`Device::at` turns that base into the device, and the device's methods touch that device's clocks
and resets alone across the three windows. It carries the order as well, clocks before resets, so
no driver repeats it. Rates are bare `u64` hertz with no typed adapter.
