# Every clock and reset in the bindings

The five domains' 265 clocks and 181 resets are public constants: `SYSTEM_CLOCK_CPU_ROOT` is
`JH7110_SYSCLK_CPU_ROOT` (0), `SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS` is
`JH7110_STGRST_SEC_AHB` (3), and so on. Each name spells the binding's identifier out, and each
constant carries it in `#[doc(alias)]` for a reader to search by. A plan names the clock it means,
not a number the type system cannot check.

The crate root's "The clock and reset names" section lists every expansion. `UTMI` expands to
`TRANSCEIVER_MACROCELL_INTERFACE` (the Universal Serial Bus (USB) 2.0 Transceiver Macrocell
Interface) and the repeated `USB` drops after `USB_0`; `JTAG` in the reset names expands to
`JOINT_TEST_ACTION_GROUP`; `DVP` expands to `DIGITAL_VIDEO_PORT`; `ISPV2` expands to `VERSION_2`
where the domain prefix already names the domain; and `MST0`, `SLV0` and `SLV` become
`MANAGER_0`, `SUBORDINATE_0` and `SUBORDINATE`. The shared kept-acronym list keeps `GPU`, `JPEG`,
`GMAC1` and `GMAC0` whole, and `MIPI` stays whole. `HIFI4` is the Cadence Tensilica HiFi 4
digital signal processor (DSP) product name, `HIFI` in `GROUP_1_HIFI` is the group-1 matrix
interconnect's binding and Linux port name (`mtrx_grp1_hifi`), not a product name, and `E24` is
the SiFive E24 32-bit RISC-V real-time control CPU core. `RTX` is not an accepted word and stays
as written because no cited source expands it. The crate root lists the other components no cited
source expands.

`bindings/` holds the two upstream headers, and a test checks every constant's number against them,
so a drifting number fails the build.
