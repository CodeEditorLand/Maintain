//! # LibraryMaintain::Fixture::Environment::Scratch::Write_Channel_Rows: write the channel rows of a scratch store
//!
//! ## Contract
//!
//! - `Fn(<Scratch>, <Rows>) -> Result<(), String>`: writes the channel rows,
//!   mapping a write error to `Err(String)`.

/// Write the channel rows of a scratch store.
pub fn Fn(
	Scratch:&Path,

	Rows:&[Store::Contract::Channel::Type],
) -> Result<(), String> {

	M!((Store::Contract::Channel::Write(Scratch, Rows)) |> Context("poisoned write"))?;

	Ok(())
}

use std::path::Path;
