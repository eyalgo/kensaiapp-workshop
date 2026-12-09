//! Reads a core's journey through the one server KensaiApp starts for it (QC-17, QC-21, QC-39).
//! This module and its children are the only ones, besides `login_environment`, that start a
//! process (QC-1).

#[cfg(feature = "testing")]
pub mod fakes;
pub mod launcher;
