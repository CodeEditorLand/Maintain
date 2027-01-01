//! # Oracle::Origin::Working::ImplSource: `Source` for `Working`
//!
//! ## Contract
//!
//! - `impl Source for Working`: revision, origin, sorted paths and exact bytes
//!   from the working tree.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Origin::Working`; the parent module owns the shared
//!   contract.

impl Source for OriginWorking {

	fn Revision(&self) -> &str { &self.Label }

	fn Origin(&self) -> String { self.Root.display().to_string() }

	fn Paths(&self) -> Result<Vec<String>, String> {
		let mut Out:Vec<String> = Vec::new();

		let Walk = WalkDir::new(&self.Root).into_iter().filter_entry(|Each| {
			match Each.file_type().is_dir() {
				true => {
					match Each.file_name().to_str() {
						Some(Name) => {
							!::Runtime::Walk::Skip::Build::Fn(&Name)

								&& !::Runtime::Walk::Skip::Cache::Fn(&Name)
						},

						None => true,
					}
				},

				false => true,
			}
		});

		for Each in Walk {
			let Entry = M!(Take_Ok(Each, It, Cause, {
				return Err(Cause.to_string());
			}));

			match Entry.file_type().is_file() {
				true => {},

				false => {
					continue;
				},
			}

			// Repository-relative and slash-normalised on every host, so the
			// report's path keys match across Windows and Unix.
			Out.push(Spatial::Path::Relative_Or::Fn(&self.Root, Entry.path()));
		}

		Out.sort();

		Ok(Out)
	}

	fn Read(&self, Path:&str) -> Result<String, String> {
		match std::fs::read_to_string(self.Root.join(Path)) {
			Ok(It) => Ok(It),

			Err(Cause) => Err(Cause.to_string()),
		}
	}
}

use walkdir::WalkDir;

use crate::Origin::Source::OriginSourceTrait as Source;

use super::OriginWorking;
