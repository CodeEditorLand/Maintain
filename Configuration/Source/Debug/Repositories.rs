//! # Debug::Repositories: print every repository and its submodules
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> Error::Result::Type<()>`: prints every repository of the
//!   tree and the submodules it declares.
//!
//! ## Limits
//!
//! - Does not write; reads `Repository::Read::Walk::Tree` and
//!   `Repository::Gitlink::Declare::Submodules`.

/// Print every repository of the tree and the submodules it declares.
pub(in crate::Debug) fn Fn(LandRoot:&Path) -> ErrorResultType<()> {

	for Each in ::Repository::Read::Walk::Tree::Fn(LandRoot)? {
		println!("repo\t{}\t{}", Each.Name, Each.Path.display());

		for Nested in ::Repository::Gitlink::Declare::Submodules::Fn(&Each)? {
			let State = match Nested.Initialised {
				true => "initialised",

				false => "declared",
			};

			println!(
				"  submodule\t{}\t{}\t{}\t{}",

				Nested.Name,

				Nested.Path.display(),

				State,

				Nested.URL
			);
		}
	}

	Ok(())
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
