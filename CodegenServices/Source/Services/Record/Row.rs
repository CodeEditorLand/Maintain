//! # CodegenServices::Services::Record::Row: one `Services.d.ts` interface, bag or derived row
//!
//! ## Contract
//!
//! - `RecordRowRow`: one `Services.d.ts` interface, bag or derived row: its
//!   name, kind, doc, fact reference, derivation, members and bag keys.

/// One `Services.d.ts` interface, bag or derived row.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct RecordRowRow {
	/// The TypeScript interface name.
	pub Name: String,

	/// `Interface`, `Bag` or `Derived`.
	pub Kind: String,

	/// The doc comment that precedes the interface, or an empty string.
	pub Doc: String,

	/// The upstream fact row for an `Interface` or `Bag`, or null.
	pub Fact: Option<FactRef>,

	/// The derivation for a `Derived` row, or null.
	pub Derived: Option<Derived>,

	/// The top-level members, in source order.
	pub Members: Vec<Member>,

	/// The `CelServicesProbe` keys, in source order.
	pub BagKeys: Vec<BagKey>,
}

/// Validates one RecordRowRow row: Name is required.
pub fn Validate_RecordRowRow(Body: &RecordRowRow) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"CodegenServicesRecordRowRow: Name is required",
		));
	}

	Ok(())
}

// Canonical CodegenServicesRecordRowRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordRowRowKind,
	"CodegenServicesRecordRowRow",
	RecordRowRow,
	Columns = ["Name", "Kind", "Doc", "Fact", "Derived", "Members", "BagKeys"],
	Validate = Validate_RecordRowRow
);

/// Canonical Container row for one RecordRowRow.
pub type RecordRowRowContainer = Carrier::Row<RecordRowRowKind>;

impl RecordRowRow {
	/// Wraps this RecordRowRow row as one canonical Container row.
	pub fn As_Container(&self) -> RecordRowRowContainer {
		RecordRowRowContainer::From_Body(
			format!("CodegenServicesRecordRowRow:{}", self.Name),
			self.clone(),
		)
	}
}

use super::{
	BagKey::RecordBagKey as BagKey,
	Derived::RecordDerived as Derived,
	FactRef::RecordFactRef as FactRef,
	Member::RecordMember as Member,
};
