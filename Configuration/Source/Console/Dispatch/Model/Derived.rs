//! # Console::Dispatch::Model::Derived: derived families and the derivation that owns each
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `derived`
//!   Console command: derived families and the derivation that owns each.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Derived families and the derivation that owns each.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	for Family in Store::Lifecycle::Derived::Families::Const {
		println!(
			"{Family}/<id>  by={}",
			match *Family {
				"Rail" => "Rail::Reduce",

				"Position" => "Position::Derive",

				"Manifest" => "Manifest::Derive_From_Rails",

				_ => "Feature::Derive",
			}
		);
	}

	Ok(())
}

use std::path::Path;
