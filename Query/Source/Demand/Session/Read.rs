//! # Query::Demand::Session::Read: read one pinned blob by its tree locator

impl super::DemandSession {

	/// Read one pinned blob by its tree locator.
	///
	/// # Errors
	///
	/// Returns an error for an unsupported locator, a missing commit, tree,
	/// entry or blob, a non-ordinary file mode, a blob above 8 MB, or non-UTF-8
	/// content.
	pub fn Read(&self, Locator:&str) -> Result<String> {
		match Locator.is_empty()

			|| Locator.contains('\\')

			|| Locator.contains(':')

			|| Locator.split('/').any(|Segment| {
				Segment.is_empty() || Segment == "." || Segment == ".."
			})

			|| !Path::new(Locator)
				.components()
				.all(|Each| matches!(Each, Component::Normal(_)))

			|| !Locator.starts_with("src/")

			|| !Locator.ends_with(".ts")

		{
			true => {
				return Err(format!(
					"unsupported upstream locator: {}",

					Locator
				));
			},

			false => {},
		}

		let Commit = M!(Take_Ok(
			self.Repository.find_commit(self.Revision),

			It,

			Cause,

			{
				return Err(Cause.to_string());
			}
		));

		let Tree = M!(Take_Ok(Commit.tree(), It, Cause, {
			return Err(Cause.to_string());
		}));

		let Entry =
			M!(Take_Ok(Tree.get_path(Path::new(Locator)), It, Cause, {
				return Err(format!("{}: {}", Locator, Cause));
			}));

		match Entry.filemode() {
			0o100644 | 0o100755 => {},

			Other => {
				return Err(format!(
					"{}: mode {:o} is not an ordinary Git blob",

					Locator, Other
				));
			},
		}

		let Blob =
			M!(Take_Ok(self.Repository.find_blob(Entry.id()), It, Cause, {
				return Err(Cause.to_string());
			}));

		match Blob.size() <= 8 * 1024 * 1024 {
			true => {},

			false => {
				return Err(format!("{} exceeds the pilot budget", Locator));
			},
		}

		match String::from_utf8(Blob.content().to_vec()) {
			Ok(It) => Ok(It),

			Err(Cause) => Err(format!("{}: {}", Locator, Cause)),
		}
	}
}

use std::path::{Component, Path};

use super::super::Contract::Result::ContractResultType as Result;
