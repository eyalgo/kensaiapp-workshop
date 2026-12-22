//! ka-desk-core: the crate's public surface. No implementation lives here.

pub mod domain;
pub mod error;
pub mod ports;

pub use domain::*;
pub use error::Error;
pub use ports::*;
