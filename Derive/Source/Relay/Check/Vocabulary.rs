//! # Derive::Relay::Check::Vocabulary: Channel wires, effect claims and explicit route keys.
//!
//! ## Contract
//!
//! - `CheckVocabulary`: Channel wires, effect claims and explicit route keys.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Check`; the parent module owns the shared
//!   contract.

/// Channel wires, effect claims and explicit route keys.
#[derive(Clone)]
pub struct CheckVocabulary {
	/// Wires declared by Common's `DefineChannels!`.
	pub Channel: BBTreeSet<String>,

	/// Claims declared by Mountain's generated `EffectClaims::Rows`.
	pub Claims: Vec<Claim::RecordClaim>,

	/// Literal keys declared by Mountain's explicit `Routes` static.
	pub Routes: BBTreeSet<String>,
}

#[path = "Vocabulary/Fn.rs"]
pub mod Fn;

#[path = "Vocabulary/Resolve.rs"]
pub mod Resolve;

// Canonical DeriveCheckVocabulary Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	CheckVocabularyKind,
	"DeriveCheckVocabulary",
	CheckVocabulary,
	Columns = ["Channel", "Claims", "Routes"]
);

/// Canonical Container row for one CheckVocabulary.
pub type CheckVocabularyContainer = Carrier::Row<CheckVocabularyKind>;

impl CheckVocabulary {
	/// Wraps this CheckVocabulary row as one canonical Container row.
	pub fn As_Container(&self) -> CheckVocabularyContainer {
		CheckVocabularyContainer::From_Body(
			String::from("DeriveCheckVocabulary"),
			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeSet;

use crate::Relay::Record::Claim;
