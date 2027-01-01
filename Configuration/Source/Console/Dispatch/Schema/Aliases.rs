//! # Console::Dispatch::Schema::Aliases: capability -> VSCode type aliases used by feature derivation
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `aliases`
//!   Console command: capability -> VSCode type aliases used by feature
//!   derivation.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Capability -> VSCode type aliases used by feature derivation.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	for (Capability, Types) in Store::Contract::Feature::Type_Aliases::Const {
		println!("{:<16} → {}", Capability, Types.join(", "));
	}

	Ok(())
}

use std::path::Path;
