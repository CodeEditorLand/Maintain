//! # Derive::Command::Project::Extraction: what one module stated
//!
//! ## Contract
//!
//! - `ProjectExtraction`: one module's `Registration` and `Contribution`
//!   records in source order, plus the registrar calls in `Unresolved`.
//! - `MUST NOT` claim completeness: every unclassified call is listed in
//!   `Unresolved` (mechanism: `Extract`'s `match` over registrar calls).
//! - `MUST` keep each list in source order (mechanism: `Vec` push order).
//!
//! ## Limits
//!
//! - Does not claim the module's registrations are complete.
//! - Does not carry the source path or a span.

/// One module's registration facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectExtraction {
	/// The command registrations, in source order.
	pub Registration: Vec<Registration::ProjectRegistration>,

	/// The menu contributions, in source order.
	pub Contribution: Vec<Contribution::ProjectContribution>,

	/// Registrar calls this vocabulary does not classify.
	pub Unresolved: Vec<String>,
}

// Canonical DeriveProjectExtraction Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectExtractionKind,
	"DeriveProjectExtraction",
	ProjectExtraction,
	Columns = ["Registration", "Contribution", "Unresolved"]
);

/// Canonical Container row for one ProjectExtraction.
pub type ProjectExtractionContainer = Carrier::Row<ProjectExtractionKind>;

impl ProjectExtraction {
	/// Wraps this ProjectExtraction row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectExtractionContainer {
		ProjectExtractionContainer::From_Body(
			String::from("DeriveProjectExtraction"),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};

use crate::Command::Project::{Contribution, Registration};
