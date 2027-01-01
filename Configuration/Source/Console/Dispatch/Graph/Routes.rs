//! # Console::Dispatch::Graph::Routes: Route rows
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `routes`
//!   Console command: Route rows.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Route rows.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	for Each in Store::Contract::Route::Read(&Path)? {
		println!(
			"{:<44} {:<18} {:<10} {:<14} {}",
			Each.Command, Each.Handler, Each.Owner, Each.Capability, Each.State
		);
	}

	Ok(())
}

use std::path::Path;
