//! The core's domain: values and, as later modules land, the rules over them.

mod core_order;
mod failure;
mod setting;

pub use failure::Failure;
pub use setting::{InstanceEntry, LastOpen, Setting};
