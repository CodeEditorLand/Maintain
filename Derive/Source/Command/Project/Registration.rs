//! # Derive::Command::Project::Registration: one installed command
//!
//! ## Contract
//!
//! - `ProjectRegistration`: one installed command registration: `Kind`
//!   (`Command` or `Alias`), the `Command` identity, and the forwarding
//!   `Detail` for an alias.
//! - `MUST` keep duplicate occurrences as separate records (mechanism: one
//!   `ProjectRegistration` per call site in `Extraction`).
//! - Refuses a handler body: the record states what was installed, not what it
//!   does (mechanism: type has no body field).
//!
//! ## Limits
//!
//! - Does not merge duplicate registrations.
//! - Does not verify that `Command` exists.

/// One command registration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectRegistration {
	/// The registration kind: `Command` or `Alias`.
	pub Kind: String,

	/// The command identity that was installed.
	pub Command: String,

	/// The forwarding target, for an alias.
	pub Detail: Option<String>,
}

/// Validates one ProjectRegistration row: Kind is required.
pub fn Validate_ProjectRegistration(
	Body: &ProjectRegistration,
) -> Result<(), String> {
	if Body.Kind.trim().is_empty() {
		return Err(String::from(
			"DeriveProjectRegistration: Kind is required",
		));
	}

	Ok(())
}

// Canonical DeriveProjectRegistration Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectRegistrationKind,
	"DeriveProjectRegistration",
	ProjectRegistration,
	Columns = ["Kind", "Command", "Detail"],
	Validate = Validate_ProjectRegistration
);

/// Canonical Container row for one ProjectRegistration.
pub type ProjectRegistrationContainer = Carrier::Row<ProjectRegistrationKind>;

impl ProjectRegistration {
	/// Wraps this ProjectRegistration row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectRegistrationContainer {
		ProjectRegistrationContainer::From_Body(
			format!("DeriveProjectRegistration:{}", self.Kind),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
