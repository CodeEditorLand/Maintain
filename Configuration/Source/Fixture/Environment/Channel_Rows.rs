//! # LibraryMaintain::Fixture::Environment::Channel_Rows: read the channel rows of a scratch store
//!
//! ## Contract
//!
//! - `Fn(<Scratch>) -> Result<Vec<Store::Channel::Type>, String>`: reads the
//!   channel rows, mapping a read error to `Err(String)`.

use std::path::Path;

/// Read the channel rows of a scratch store.
pub fn Fn(Scratch:&Path) -> Result<Vec<Store::Channel::Type>, String> {

	Store::Channel::Read(Scratch)
		.map_err(|Each| format!("channels read: {Each}"))
}
