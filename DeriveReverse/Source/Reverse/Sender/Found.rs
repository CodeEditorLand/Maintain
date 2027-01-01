//! # DeriveReverse::Reverse::Sender::Found: Every sender key the extractor found, with its sender files and kinds.
//!
//! ## Contract
//!
//! - `SenderFound`: every sender key the extractor found, with its sender files
//!   and kinds.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Sender`; the parent module owns the
//!   shared contract.

/// Every sender key the extractor found, with its sender files and kinds.
#[derive(Clone)]
pub struct SenderFound {
	/// Key to the slash-normalised sender files that witness it.
	pub Keys: BBTreeMap<String, Vec<String>>,

	/// Key to the sender kinds (`Notification`/`Request`) seen for it.
	pub Kinds: BBTreeMap<String, BBTreeSet<String>>,
}

// Canonical DeriveReverseSenderFound Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	SenderFoundKind,
	"DeriveReverseSenderFound",
	SenderFound,
	Columns = ["Keys", "Kinds"]
);

/// Canonical Container row for one SenderFound.
pub type SenderFoundContainer = Carrier::Row<SenderFoundKind>;

impl SenderFound {
	/// Wraps this SenderFound row as one canonical Container row.
	pub fn As_Container(&self) -> SenderFoundContainer {
		SenderFoundContainer::From_Body(
			String::from("DeriveReverseSenderFound"),
			self.clone(),
		)
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
