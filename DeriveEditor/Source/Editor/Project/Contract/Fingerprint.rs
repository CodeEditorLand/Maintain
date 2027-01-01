//! # DeriveEditor::Editor::Project::Contract::Fingerprint: Four digests over one projection, so invalidation can be scoped.
//!
//! ## Contract
//!
//! - `ContractFingerprint`: Four digests over one projection, so invalidation
//!   can be scoped.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Contract`; the parent module
//!   owns the shared contract.

/// Four digests over one projection, so invalidation can be scoped.
///
/// A comment change must not invalidate a generated executable; a comparison
/// change must. One digest cannot tell those apart, so there are four. They
/// are deliberately not a Salsa revision: this is the durable fact a later
/// Salsa session would compare against, not the session itself.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct ContractFingerprint {
	/// The source text, byte for byte.
	pub Source: u64,

	/// The lowered behaviour, with spans and notes excluded, so moving a
	/// member or reflowing a comment does not read as a behavioural change.
	pub Behaviour: u64,

	/// The declared surface: type names, field types, parameter and result
	/// types, and variant values. No bodies.
	pub Contract: u64,

	/// The comment text, in source order.
	///
	/// Separate from `Source` so a documentation-only change can be told from
	/// a whitespace change: both move `Source`, only one moves this.
	pub Documentation: u64,
}

// Canonical DeriveEditorContractFingerprint Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ContractFingerprintKind,
	"DeriveEditorContractFingerprint",
	ContractFingerprint,
	Columns = ["Source", "Behaviour", "Contract", "Documentation"]
);

/// Canonical Container row for one ContractFingerprint.
pub type ContractFingerprintContainer = Carrier::Row<ContractFingerprintKind>;

impl ContractFingerprint {
	/// Wraps this ContractFingerprint row as one canonical Container row.
	pub fn As_Container(&self) -> ContractFingerprintContainer {
		ContractFingerprintContainer::From_Body(
			format!("DeriveEditorContractFingerprint:{}", self.Source),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
