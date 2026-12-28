//! # LibraryMaintain::Fixture::Environment::Scratch::Channel_Rows: read the channel rows of a scratch store
//!
//! ## Contract
//!
//! - `Fn(<Scratch>) -> Result<Vec<Store::Contract::Channel::Type>, String>`:
//!   reads the channel rows, mapping a read error to `Err(String)`.

/// Read the channel rows of a scratch store.
pub fn Fn(
	Scratch:&Path,
) -> Result<Vec<Store::Contract::Channel::Type>, String> {

	M!((Store::Contract::Channel::Read(Scratch)) |> Context("channels read"))
}

use std::path::Path;
