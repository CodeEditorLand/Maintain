//! # Oracle::Origin::Git: a source pinned to a Git commit
//!
//! ## Contract
//!
//! - `OriginGit`: a pinned commit: these bytes belong to that revision because
//!   Git says so; `Open` opens one commit and `ImplSource` reads its tree.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Origin`; the parent module owns the shared contract.

pub mod ImplSource;

pub mod Open;

/// A pinned commit: these bytes belong to that revision because Git says so.
///
/// This is the source that turns a revision in the evidence from a claim into a
/// fact. `Working` exists for a developer scan; `Git` exists for a
/// construction, where reading whatever happens to be on disk would make the
/// observation depend on state the pin does not name.
#[derive(Clone)]
pub struct OriginGit {
	Repository: Arc<git2::Repository>,

	Revision: String,

	Tree: git2::Oid,
}

// Canonical OracleOriginGit Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	OriginGitKind,
	"OracleOriginGit",
	OriginGit,
	Columns = ["Repository", "Revision", "Tree"]
);

/// Canonical Container row for one OriginGit.
pub type OriginGitContainer = Carrier::Row<OriginGitKind>;

impl OriginGit {
	/// Wraps this OriginGit row as one canonical Container row.
	pub fn As_Container(&self) -> OriginGitContainer {
		OriginGitContainer::From_Body(
			format!("OracleOriginGit:{}", self.Revision),
			self.clone(),
		)
	}
}

use std::sync::Arc;
