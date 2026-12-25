# The two device trees

The upstream device tree names one controller node per domain (`starfive,jh7110-stgcrg`, `-aoncrg`,
`-syscrg`, `-ispcrg`, `-voutcrg`). The vendor U-Boot tree a VisionFive 2 boots with names a clock
node (`starfive,jh7110-clkgen`, `-clk-isp`, `-clk-vout`) and one reset node
(`starfive,jh7110-reset`), each carrying the windows its `reg-names` tells apart. Each domain's
window constant, such as `SYSTEM_WINDOW`, lists those spellings in the order to try them. Find the
first node carrying one, and hand its `reg`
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
caller does not know. The vendor tree numbers its clocks and resets across the domains in one list,
and the walk splits out the system (SYS), System-Top-Group (STG) and `AON` ones; an image signal
processor (ISP) or video output (VOUT) specifier is `Other`. It refuses a property that is not whole
specifiers, and a JH7110 provider of other than one cell, and then yields nothing, since the rest of
that list is unreadable.

A step read from a tree is what the node names, not a known gate. Every number inside a domain's
counts becomes an enable or a release, whether or not its word has a gate. The upstream `gmac0`
node names `JH7110_AONCLK_GMAC0_TX_INV` (6), whose word has no gate. It names neither the transmit
gate (5) nor the parent of `gtxc` (108). OpenBSD's `stfclock_enable_jh7110_aon` turns 6 into 5 and
passes over every number that is not a gate it knows ([`stfclock.c`][openbsd-stfclock]). For
`gmac0`, walk `Gmac0BringUp` instead of the node. `gmac1` has `Gmac1BringUp` and
`gmac1_transmit_parent`; the caller states both ports' parents through `EthernetTransmitParents`,
and the device table carries no built-in parent.

Validate first, then walk and act: `validate()` walks a clone to the end and answers the first
error, so the walk refuses a malformed fifth specifier before the first four touch a register. The
pattern assumes the lookup answers the same on both walks. The walk copies nothing and has no
capacity, so it reads a node with nine steps (a Peripheral Component Interconnect (PCI) Express port) whole. OpenBSD acts during its
walk: `clock_enable_all` and `reset_deassert_all` (in `ofw_clock.h`) pass index -1 to
`clock_enable_idx` and `reset_deassert_idx` of [`ofw_clock.c`][openbsd-ofw-clock], which act on each
entry as they read it. OpenBSD's `clock_next_clock` also reads an absent `#clock-cells` as zero
cells, where this walk refuses it. `bring_up_specifiers` acts as OpenBSD does, one specifier at a
time, so call `validate()` first. It refuses a specifier it makes no step of.

[openbsd-ofw-clock]: https://github.com/openbsd/src/blob/67bfa48e18f3f4f81c6fac4fde6b56b5a5ffc2c1/sys/dev/ofw/ofw_clock.c
[openbsd-stfclock]: https://github.com/openbsd/src/blob/67bfa48e18f3f4f81c6fac4fde6b56b5a5ffc2c1/sys/arch/riscv64/dev/stfclock.c
