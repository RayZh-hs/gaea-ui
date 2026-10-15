//! Independently implemented terrain graph, command session, and scalar evaluator.
//!
//! No Gaea binary code or assets are used. The current terrain kernels are visual
//! approximations; the stable command boundary is separate from the native UI.

pub mod export;
mod model;
mod registry;
mod session;
mod terrain;

pub use export::{encode_pgm16, encode_raw16, try_encode_pgm16, try_encode_raw16};
pub use model::*;
pub use registry::*;
pub use session::{Session, COMMANDS};
pub use terrain::{Evaluation, Heightfield, TerrainEngine};
