//! # GeneratorRegistry::Generator::Generator_Source_Directories: unique generator source directories
//!
//! ## Contract
//!
//! - `Fn`: unique generator source directories.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Generator`; the parent owns the shared contract.

/// The canonical source directories of every registered generator, derived from
/// the `Source` parent directory of each `Generators()` row in committed order.
pub fn Fn() -> Vec<&'static str> {
	let mut Out: Vec<&'static str> = Vec::new();

	for Row in Generators() {
		let Directory = match Row.Source.rsplit_once('/') {
			Some((Parent, _)) => Parent,

			None => Row.Source,
		};

		if !Directory.is_empty() && !Out.contains(&Directory) {
			Out.push(Directory);
		}
	}

	Out
}

use crate::Generator::Generators::Fn as Generators;
