# What the proofs cover

Kani harnesses (`cargo kani`, stock Kani) prove the following, each with a falsification patch
under `falsifications/` that makes it fail at its own assertion:

- `ClockWord::with_parent` changes only the clock parent field and `ClockWord::with_divider` only
  the divider field, so every other bit of the word keeps its value. Each setter refuses a value too
  wide for its field rather than cut it to its low bits.
- For every domain and every index, `clock_offset` and `reset_bit` answer `None` past the domain's
  counts. Otherwise they answer a word-aligned offset inside the domain, a reset mask of exactly one
  bit, and assert and status words the same distance from their first words.
- For every domain, every index and a window at any base of any size, `clock_physical_address` and
  `reset_bit_physical_addresses` answer the base plus those offsets. They do so exactly when each word is whole
  inside the window, below the end of the 64-bit address space and word-aligned, and answer `None`
  otherwise.
- Every fixed plan holds only ids in its domain, enables every clock before it releases any reset,
  and picks a clock's parent before enabling that clock. The fixed plans are those of the TRNG (true random number generator), the PMIC (power management
  integrated circuit) bus, both Secure Digital (SD) and MultiMediaCard (MMC) slots, and the
  Peripheral Component Interconnect (PCI) Express ports.
- Every fixed teardown holds only ids in its domain and asserts every reset before it gates any
  clock. Each is the reverse of its bring-up plan.
- The Ethernet controller's plan, in the order `Gmac0BringUp::steps` exports, takes its three system (SYS)
  clocks first and its always-on steps after. It holds to the same rules in each domain, with no
  transmit parent and with either of the two. Both Ethernet ports take their parent from the
  caller's `EthernetTransmitParents`; the table carries no built-in parent, and a port with none
  stated is refused with `Error::NoTransmitParent` before any access.
- The Ethernet controller's teardown, in the order `tear_down_gmac0` walks it, takes its two
  always-on resets first, then its always-on clocks, then its SYS clocks, so every reset assert comes
  before the first gate.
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
- `clock_hertz` always answers: with both of `axi_cfg0`'s words symbolic, its chain answers a rate
  no greater than the largest source rate or a refusal, and a clock past any of the five tables gets a
  refusal and no out-of-range index.
- A zero divider field gets a refusal: for any `bus_root` word and any `axi_cfg0` word whose
  divider field reads zero, `clock_hertz` refuses `axi_cfg0` with `RateError::ZeroDivider`.
- The walk, over a window whose every read answers any word, for any plan of three System-Top-Group (STG) steps with
  any identifiers and parents and a bound up to two:
  - writes every clock word before its first reset write, when the plan ungates before it releases;
  - writes a parent with the enable bit as found, before it enables that clock, and does the same
    for the Ethernet transmit clock with either parent;
  - reads a reset's status word no more than the bound after its write, finishes only on a read
    that shows the line released, and never finishes with a bound of zero (bounds up to four);
  - writes once for each step it takes, once more when the step that stopped it wrote, and never
    after;
  - writes only the bits its step names: bit 31, the parent field, or the one reset bit.
- The teardown walk, over the same kind of window, asserts every reset before its first gate write
  when the plan asserts before it gates. Its other properties are the walk's, with the line shown
  asserted, and it writes only bit 31 or the one reset bit.

- For every device in the table and every word its windows answer, `Device::bring_up` stores only
  to that device's own words, and a store to a reset assert word changes no other device's line.
  It stores every clock word, including a stated parent step, before its first reset assert word
  store.
- For every device in the table and every word its windows answer, a failed `Device::bring_up`
  stores exactly once per step taken up to and including the failed step and nothing after it. With
  that order, a failed clock step leaves every reset word unstored.
- For each device and every `usize` index, `Device::clock` and `Device::reset` answer `Some`
  exactly below the device's own count. The two read lookups answer `Ok` below it and
  `Error::IndexOutOfRange` at or past it, and no read lookup stores a word.
- For every device in the table, when the windows keep every store, `Device::set_rate` answers
  a rate at or below the request, with the clock's enable bit as found and the clock gated by the
  first store, or refuses and stores nothing. When `bus_root` selects PLL2 (phase-locked loop 2)
  and the syscon word names no valid mode or a feedback divider of zero, it refuses with that
  fault and stores nothing.

The 37 harnesses of the device table sit in `device_verification`, and the 28 plan and domain
harnesses sit in `verification`, for 65 in all. Each harness has its falsification patch under
`falsifications/<module.path>.<harness>.patch`.
