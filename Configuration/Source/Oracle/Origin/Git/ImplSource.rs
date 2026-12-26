//! # Oracle::Origin::Git::ImplSource: `Source` for `Git`
//!
//! ## Contract
//!
//! - `impl Source for Git`: revision, origin, sorted blob paths and exact bytes
//!   from the pinned commit.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Origin::Git`; the parent module owns the shared
//!   contract.

impl Source for Struct {

	fn Revision(&self) -> &str { &self.Revision }

	fn Origin(&self) -> String {
		format!("{}@{}", self.Repository.path().display(), self.Revision)
	}

	fn Paths(&self) -> Result<Vec<String>, String> {
		let Tree =
			M!(Take_Ok(self.Repository.find_tree(self.Tree), It, Cause, {
				return Err(Cause.to_string());
			}));

		let mut Out:Vec<String> = Vec::new();

		crate::Oracle::Origin::Collect::Fn(
			&self.Repository,

			&Tree,

			"",

			&mut Out,
		)?;

		Out.sort();

		Ok(Out)
	}

	fn Read(&self, Path:&str) -> Result<String, String> {
		let Tree =
			M!(Take_Ok(self.Repository.find_tree(self.Tree), It, Cause, {
				return Err(Cause.to_string());
			}));

		let Entry = M!(Take_Ok(
			Tree.get_path(std::path::Path::new(Path)),

			It,

			Cause,

			{
				return Err(format!("{}: {}", Path, Cause));
			}
		));

		match Entry.filemode() {
			0o100644 | 0o100755 => {},

			Other => {
				return Err(format!(
					"{}: mode {:o} is not an ordinary Git blob",

					Path, Other
				));
			},
		}

		let Blob =
			M!(Take_Ok(self.Repository.find_blob(Entry.id()), It, Cause, {
				return Err(Cause.to_string());
			}));

		match String::from_utf8(Blob.content().to_vec()) {
			Ok(It) => Ok(It),

			Err(Cause) => Err(format!("{}: {}", Path, Cause)),
		}
	}
}

use crate::Oracle::Origin::Source::Trait as Source;

use super::Struct;
