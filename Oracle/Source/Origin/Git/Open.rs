//! # Oracle::Origin::Git::Open: open one pinned commit
//!
//! ## Contract
//!
//! - `Struct::Open(Root:&Path, Revision:&str) -> Result<Struct, String>`: open
//!   one commit; the revision must be a full commit ID present here.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Origin::Git`; the parent module owns the shared
//!   contract.

impl OriginGit {

	/// Open one commit. The revision must be a full commit ID present here.
	///
	/// # Errors
	///
	/// Returns an error when `Revision` is not a 40-character hex ID, when
	/// `Root` is not a Git repository, when the commit is absent, or when its
	/// tree cannot be read.
	pub fn Open(Root:&Path, Revision:&str) -> Result<Self, String> {
		match Revision.len() == 40
			&& Revision.bytes().all(|Byte| Byte.is_ascii_hexdigit())

		{
			true => {},

			false => {
				return Err("a full 40-character commit ID is required".into());
			},
		}

		let Repository =
			M!(Take_Ok(git2::Repository::open(Root), It, Cause, {
				return Err(format!("{}: {}", Root.display(), Cause));
			}));

		let Oid = M!(Take_Ok(git2::Oid::from_str(Revision), It, Cause, {
			return Err(Cause.to_string());
		}));

		let Commit = M!(Take_Ok(Repository.find_commit(Oid), It, Cause, {
			return Err(format!(
				"{}: the pin is not in this repository: {}",

				Revision, Cause
			));
		}));

		let Tree = M!(Take_Ok(Commit.tree(), It, Cause, {
			return Err(Cause.to_string());
		}));

		let TreeID = Tree.id();

		// `Commit` and `Tree` both borrow the repository, so both are released
		// before it moves into the source.
		drop(Tree);

		drop(Commit);

		Ok(Self {
			Repository:Arc::new(Repository),

			Revision:Revision.to_ascii_lowercase(),

			Tree:TreeID,
		})
	}
}

use std::path::Path;

use std::sync::Arc;

use super::OriginGit;
