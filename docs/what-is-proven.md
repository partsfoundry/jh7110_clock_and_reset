# What is proven

Kani harnesses (`cargo kani`, stock Kani) prove, each with a falsification patch under
`falsifications/` that makes it fail at its own assertion, that:

- every setter changes only its own field, and every offset, mask and physical address stays inside
  its domain and window;
- every fixed bring-up plan and teardown plan holds only ids of its domain. A bring-up enables every
  clock before it releases a reset, and a teardown asserts every reset before it gates a clock;
- the walks write in the order a plan names, write only the bits a step names, stop at the first
  refusal, and read a reset's status no more than the bound;
- `clock_hertz` always answers with a rate or a refusal, and refuses a zero divider field.

[`proofs.md`](proofs.md) lists each property and its limits.

Each harness has a falsification record at `falsifications/<module.path>.<harness>.patch`.
[`README.md`](../README.md)'s "Running one falsification patch" section shows how to watch one fail.

Not proved: that a plan's order is the one the silicon needs, which only a board shows. The proofs
also leave out the walk when the lookup names another provider or fails, walks of more than three
specifiers, the vendor tree's numbering, the Secure Digital (SD) divider arithmetic and the rate tree's values on
silicon. Of the rate chains, the proofs cover only `axi_cfg0`'s and the clock numbers past each
table. The host tests cover those cases by example, and one walks every clock in every table to a
source. They also pin every offset against the numbering of both the upstream device-tree bindings
and the vendor U-Boot, the order of each plan and each refusal.
