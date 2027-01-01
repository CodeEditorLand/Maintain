//! # DeriveReverse::Reverse::Protocol::Struct: one `ExtHost*` proxy shape and the methods its interface declares.
//!
//! ## Contract
//!
//! - `ReverseProtocolRow`: one `ExtHost*` proxy shape and the methods its
//!   interface declares.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Protocol`; the parent module owns the
//!   shared contract.

/// One `ExtHost*` proxy shape and the methods its interface declares.
#[derive(Clone)]
pub struct ReverseProtocolRow {
	/// Every known ext-host shape name: proxy IDs plus interface names with
	/// `Shape` removed.
	pub Shapes: BBTreeSet<String>,

	/// Proxy ID to its declared method names and signatures.
	pub Members: BBTreeMap<String, BBTreeMap<String, String>>,

	/// Method name to every `ExtHost*` proxy ID that declares it.
	pub Owners: BBTreeMap<String, Vec<String>>,

	/// Every `MainThread*Shape` method name, recorded as the opposite
	/// direction of the protocol.
	pub MainThread: BBTreeSet<String>,
}

// Canonical DeriveReverseReverseProtocolRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ReverseProtocolRowKind,
	"DeriveReverseReverseProtocolRow",
	ReverseProtocolRow,
	Columns = ["Shapes", "Members", "Owners", "MainThread"]
);

/// Canonical Container row for one ReverseProtocolRow.
pub type ReverseProtocolRowContainer = Carrier::Row<ReverseProtocolRowKind>;

impl ReverseProtocolRow {
	/// Wraps this ReverseProtocolRow row as one canonical Container row.
	pub fn As_Container(&self) -> ReverseProtocolRowContainer {
		ReverseProtocolRowContainer::From_Body(
			String::from("DeriveReverseReverseProtocolRow"),
			self.clone(),
		)
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
