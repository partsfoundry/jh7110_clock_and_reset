# Clock and reset traits

The crate implements no clock or reset trait and has no feature for one. A caller that already
speaks such a trait writes a small adapter over the public pieces: `clock_offset`, `reset_bit`, a
`RegisterAccess` of its own, and `bring_up`.

The crate's `Registers` trait is its own device-table window trait, not a framework clock or reset
trait. `RegisterAccess<D>` ties a plan walk to one domain at compile time, and `Registers` picks a
window at run time by `WindowName`. Both share one `take_step` engine, and blanket
`RegisterAccess<D>` implementations forward to `Registers`.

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
- FreeBSD's `clknode` and `hwreset` and Linux's frameworks are C interfaces to a kernel's registry,
  not Rust traits.

An adapter belongs in a separate crate, written when a driver outside this one wants it.
