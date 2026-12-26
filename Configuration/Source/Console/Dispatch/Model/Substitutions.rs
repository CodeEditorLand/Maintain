//! # Console::Dispatch::Model::Substitutions: substitution records (boundary, contract, impl, verification, retired), optional filter
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the
//!   `substitutions` Console command: substitution records (boundary, contract,
//!   impl, verification, retired), optional filter.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Substitution records (boundary, contract, impl, verification, retired),
/// optional filter.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Filter = Words.get(1).cloned();

	for Each in Store::Interface::Substitution::Read(&Path)? {
		match &Filter {
			Some(Filter) => {
				if !Each.Boundary.contains(&Filter[..])

					&& !Each.ID.contains(&Filter[..])

				{
					continue;
				}
			},

			None => {},
		}

		println!(
			"{} boundary={} contract={} impl={} verification={} \
			 retired={}",
			Each.ID,

			Each.Boundary,

			Each.Contract,

			Each.Impl,

			Each.Verification,

			Each.Retired
		);
	}

	Ok(())
}

use std::path::Path;
