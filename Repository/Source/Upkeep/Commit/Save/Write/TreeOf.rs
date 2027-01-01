//! # Repository::Upkeep::Commit::Save::Write::TreeOf: The body of the tree build; `Sparse` removes the copy after it returns.

/// The body of the tree build; `Sparse` removes the copy after it returns.
///
/// `Head` is `None` for a repository with no commits yet: the copy is cleared
/// instead of filled from a tree that does not exist, so the first save of a
/// fresh repository commits exactly its staged entries.
pub fn Fn(
	Copy: &Path,

	Real: &git2::Index,

	Head: Option<&git2::Tree<'_>>,

	Files: &[String],

	Handle: &git2::Repository,
) -> ErrorResultType<git2::Oid> {
	let mut Temp = git2::Index::open(Copy).map_err(|Cause| {
		RuntimeErrorEnum::Git(format!("open {}: {}", Copy.display(), Cause))
	})?;

	match Head {
		Some(Found) => {
			Temp.read_tree(Found).map_err(|Cause| {
				RuntimeErrorEnum::Git(format!("read-tree: {}", Cause))
			})?;
		},

		None => {
			Temp.clear().map_err(|Cause| {
				RuntimeErrorEnum::Git(format!("clear: {}", Cause))
			})?;
		},
	}

	for Each in Files {
		let At = Path::new(Each);

		match Real.get_path(At, 0) {
			Some(Entry) => {
				Temp.add(&Entry).map_err(|Cause| {
					RuntimeErrorEnum::Git(format!(
						"add {}: {}",
						At.display(),
						Cause
					))
				})?;
			},

			None => {
				let _ = Temp.remove_path(At);
			},
		}
	}

	Temp.write_tree_to(Handle).map_err(|Cause| {
		RuntimeErrorEnum::Git(format!("write-tree: {}", Cause))
	})
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
