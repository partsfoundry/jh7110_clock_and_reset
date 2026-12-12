//! **Every clock and reset the upstream device-tree bindings name in the five domains this
//! crate describes**, as constants of each domain's own identifier type.
//!
//! The module is private: its constants are re-exported at the crate root, and the crate
//! documentation gives the rules the names follow. `tests` reads the two headers kept in the
//! repository.

mod clock;
mod image_signal_processor;
mod reset;
mod video_output;

pub use clock::*;
pub use image_signal_processor::*;
pub use reset::*;
pub use video_output::*;

#[cfg(test)]
mod tests;
