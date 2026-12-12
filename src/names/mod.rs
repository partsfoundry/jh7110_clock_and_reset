//! **Every clock and reset the upstream device-tree bindings name in the three domains this
//! crate describes**, as constants of each domain's own identifier type.
//!
//! The module is private: its constants are re-exported at the crate root, and the crate
//! documentation gives the rules the names follow. `tests` reads the two headers kept in the
//! repository.

mod clock;
mod reset;

pub use clock::*;
pub use reset::*;

#[cfg(test)]
mod tests;
