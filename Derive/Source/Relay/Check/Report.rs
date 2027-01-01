//! # Derive::Relay::Check::Report: Resolved and unresolved keys plus dangling values.
//!
//! ## Contract
//!
//! - `CheckReportRow`: Resolved and unresolved keys plus dangling values.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Check`; the parent module owns the shared
//!   contract.

/// Resolved and unresolved keys plus dangling values.
#[derive(Clone)]
pub struct CheckReportRow {
	/// Table keys whose shape and method both exist in `MainContext`.
	pub Resolved: Vec<String>,

	/// Table keys absent from `MainContext`, in declaration order.
	pub Unresolved: Vec<String>,

	/// `(Key, Wire)` rows whose wire resolves against no vocabulary
	/// source.
	pub Dangling: Vec<(String, String)>,

	/// `(Key, Evidence)` rows whose wire resolved.
	pub Evidence: Vec<(String, String)>,
}

// Canonical DeriveCheckReportRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	CheckReportRowKind,
	"DeriveCheckReportRow",
	CheckReportRow,
	Columns = ["Resolved", "Unresolved", "Dangling", "Evidence"]
);

/// Canonical Container row for one CheckReportRow.
pub type CheckReportRowContainer = Carrier::Row<CheckReportRowKind>;

impl CheckReportRow {
	/// Wraps this CheckReportRow row as one canonical Container row.
	pub fn As_Container(&self) -> CheckReportRowContainer {
		CheckReportRowContainer::From_Body(
			String::from("DeriveCheckReportRow"),
			self.clone(),
		)
	}
}
