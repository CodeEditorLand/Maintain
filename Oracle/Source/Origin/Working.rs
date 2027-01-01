//! # Oracle::Origin::Working: a working tree labelled by the caller
//!
//! ## Contract
//!
//! - `OriginWorking`: a working tree, labelled with a revision the caller
//!   asserts.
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
#[derive(Clone)]
pub struct OriginWorking {
	/// The working-tree root.
	pub Root: PathBuf,

	/// The revision label the caller asserts.
	pub Label: String,
}

/// Validates one OriginWorking row: Label is required.
pub fn Validate_OriginWorking(Body: &OriginWorking) -> Result<(), String> {
	if Body.Label.trim().is_empty() {
		return Err(String::from("OracleOriginWorking: Label is required"));
	}

	Ok(())
}

// Canonical OracleOriginWorking Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	OriginWorkingKind,
	"OracleOriginWorking",
	OriginWorking,
	Columns = ["Root", "Label"],
	Validate = Validate_OriginWorking
);

/// Canonical Container row for one OriginWorking.
pub type OriginWorkingContainer = Carrier::Row<OriginWorkingKind>;

impl OriginWorking {
	/// Wraps this OriginWorking row as one canonical Container row.
	pub fn As_Container(&self) -> OriginWorkingContainer {
		OriginWorkingContainer::From_Body(
			format!("OracleOriginWorking:{}", self.Label),
			self.clone(),
		)
	}
}

use std::path::PathBuf;
