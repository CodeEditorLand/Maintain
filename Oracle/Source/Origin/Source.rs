//! # Oracle::Origin::Source: where a corpus's bytes come from
//!
//! ## Contract
//!
//! - `OriginSourceTrait`: a pinned source of module paths and bytes, labelled with one
//!   revision.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Origin`; the parent module owns the shared contract.

/// Where a corpus's bytes come from.
///
/// Oracle observes; the source acquires. Keeping the two apart is what makes a
/// revision in the evidence mean anything: a source that reads a working tree
/// cannot honestly claim a commit, and a source that reads a commit cannot see
/// an uncommitted edit. `Fn` takes text and never asks where it came from.
pub trait OriginSourceTrait {

	/// The revision every path and every byte in this source belongs to.
	fn Revision(&self) -> &str;

	/// Where the bytes came from, as this source names itself.
	fn Origin(&self) -> String;

	/// Every module path this source exposes, sorted.
	///
	/// Sorted, because directory traversal order is not a canonical identity: a
	/// corpus that varied with the filesystem would make a record's position
	/// depend on the machine that produced it.
	///
	/// # Errors
	///
	/// Returns an error when the source cannot enumerate its paths.
	fn Paths(&self) -> Result<Vec<String>, String>;

	/// The exact bytes at one path.
	///
	/// # Errors
	///
	/// Returns an error when the path cannot be read from the source.
	fn Read(&self, Path:&str) -> Result<String, String>;
}
