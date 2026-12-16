# Every clock and reset in the bindings

The five domains' 265 clocks and 181 resets are public constants: `SYSTEM_CLOCK_CPU_ROOT` is
`JH7110_SYSCLK_CPU_ROOT` (0), `SYSTEM_TOP_GROUP_RESET_SECURITY_ADVANCED_HIGH_PERFORMANCE_BUS` is
`JH7110_STGRST_SEC_AHB` (3), and so on. Each name spells the binding's identifier out, and each
constant carries it in `#[doc(alias)]` for a reader to search by. The `names` module lists the expansions
and the components no cited source expands. A plan names the clock it means,
not a number the type system cannot check.

`bindings/` holds the two upstream headers, and a test checks every constant's number against them,
so a drifting number fails the build.
