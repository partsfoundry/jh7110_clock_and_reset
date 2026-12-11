//! **Every clock and reset the upstream device-tree bindings name in the three domains this
//! crate describes**, as constants of each domain's own identifier type.
//!
//! The module is `names` because it holds the bindings' names; the test table in `tests` reads
//! the two headers kept in the repository.

mod clock;
mod reset;

pub use clock::*;
pub use reset::*;

#[cfg(test)]
mod tests;
