//! # Oracle::Origin::Working: a working tree labelled by the caller
//!
//! ## Contract
//!
//! - `Struct`: a working tree, labelled with a revision the caller asserts.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Origin`; the parent module owns the shared contract.

pub mod ImplSource;

/// A working tree, labelled with a revision the caller asserts.
///
/// The label is a claim, not a proof: it is truthful only when the tree is
/// checked out at that revision with no uncommitted edits. A caller that needs
/// the pin to be a fact acquires the bytes from Git and supplies its own
/// `Source`; this type exists so a developer scan can still be labelled.
pub struct Struct {

	/// The working-tree root.
	pub Root:PathBuf,

	/// The revision label the caller asserts.
	pub Label:String,
}

use std::path::PathBuf;
