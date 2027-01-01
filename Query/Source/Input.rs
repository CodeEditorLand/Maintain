//! # Query::Input: the identity record, as a tracked input
//!
//! ## Contract
//!
//! - `Struct { Record }`: one Salsa input carrying the whole
//!   `Identity::IdentityIdentity` record.
//! - `MUST` be set by the caller, so no tracked query performs I/O (mechanism:
//!   `#[salsa::input]` type).
//! - Refuses a partial record: the input carries the whole record (mechanism:
//!   type - one `Record` field).
//!
//! ## Limits
//!
//! - Does not capture or validate the record; the caller supplies it.
//! - Does not guarantee invalidation beyond changing the input value; Salsa
//!   owns that.

/// One identity record, tracked.
#[salsa::input]
pub struct QueryInputRow {
	/// The record the build captured.
	pub Record: Identity::IdentityIdentity,
}

/// Canonical Container kind for QueryInputRow.
Carrier::Define_Container_Kind!(
	QueryInputRowKind,
	"QueryQueryInputRow",
	QueryInputRow,
	Columns = []
);

/// Canonical Container row for one QueryInputRow.
pub type QueryInputRowContainer = Carrier::Row<QueryInputRowKind>;

impl QueryInputRow {
	/// Wraps this QueryInputRow row as one canonical Container row.
	pub fn As_Container(&self) -> QueryInputRowContainer {
		QueryInputRowContainer::From_Body(
			String::from("QueryQueryInputRow"),
			self.clone(),
		)
	}
}
