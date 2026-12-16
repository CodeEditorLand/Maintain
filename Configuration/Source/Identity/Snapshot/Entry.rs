//! # Identity::Snapshot::Entry: one path and the bytes it holds
//!
//! ## What this is
//!
//! A package-relative path and the digest of its working-tree bytes, or a null
//! digest when the path is named by the index and absent from the tree.
//!
//! ## Why it exists
//!
//! A dirty working tree has no commit to name it, so the only thing that can
//! distinguish two dirty trees is the content of the files that differ. Hashing
//! the bytes rather than recording a modification time is what makes the
//! difference reproducible on another machine, in another checkout, at another
//! time.
//!
//! ## What it refuses
//!
//! - A modification time: two checkouts of the same bytes would differ, and two
//!   different bytes written in one second would not.
//! - An absolute path: the path is relative to the package, so a checkout that
//!   moved did not become another build.
//! - An empty digest for an empty file: an empty file hashes to the digest of
//!   no bytes, and an absent path is `None`, which is a different fact.
//! - A directory: a directory has no bytes; only files appear here.

use serde::{Deserialize, Serialize};

/// One path in the working tree, and the digest of its bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The path, relative to the package root, with `/` separators.
	pub Path:String,

	/// The digest of the working-tree bytes, or `None` when the path is
	/// absent.
	pub Digest:Option<super::super::Digest::Type>,
}
