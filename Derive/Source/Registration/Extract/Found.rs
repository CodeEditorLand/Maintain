//! # Derive::Registration::Extract::Found: What one pass produced.
//!
//! ## Contract
//!
//! - `ExtractFoundRow`: what one pass produced.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Registration::Extract`; the parent module owns the
//!   shared contract.

/// What one pass produced.
#[derive(Clone)]
pub struct ExtractFoundRow {
	/// The registrations it understood.
	pub Records: Vec<Service::ProjectService>,

	/// Every call site whose callee is `registerSingleton` or `services.set`
	/// on `services`.
	pub Candidate: u32,
}

// Canonical DeriveExtractFoundRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ExtractFoundRowKind,
	"DeriveExtractFoundRow",
	ExtractFoundRow,
	Columns = ["Records", "Candidate"]
);

/// Canonical Container row for one ExtractFoundRow.
pub type ExtractFoundRowContainer = Carrier::Row<ExtractFoundRowKind>;

impl ExtractFoundRow {
	/// Wraps this ExtractFoundRow row as one canonical Container row.
	pub fn As_Container(&self) -> ExtractFoundRowContainer {
		ExtractFoundRowContainer::From_Body(
			format!("DeriveExtractFoundRow:{}", self.Candidate),
			self.clone(),
		)
	}
}

use crate::Registration::Project::Service;
