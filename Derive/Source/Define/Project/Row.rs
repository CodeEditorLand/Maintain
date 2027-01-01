//! # Derive::Define::Project::Row: one build-time define and its derivation
//!
//! ## Contract
//!
//! - `ProjectRowRow`: one `(Define, Env, Default, Kind)` row, in declaration
//!   order.
//! - `MUST` keep the four source strings verbatim; the row is data, not an
//!   evaluation (mechanism: plain `String` fields).
//!
//! ## Limits
//!
//! - Does not validate `Kind` against the closed union `Dev | Build | Env`; the
//!   consumer mirror's type is the gate.
//! - Does not resolve the environment variable `Env` or the default value.

/// One build-time define row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectRowRow {
	/// The identifier the bundler substitutes (`__DEV__`,
	/// `import.meta.env.Render`).
	pub Define: String,

	/// The environment variable that supplies the value.
	pub Env: String,

	/// The fallback when the environment variable is absent.
	pub Default: String,

	/// The derivation kind: `Dev`, `Build` or `Env`.
	pub Kind: String,
}

/// Validates one ProjectRowRow row: Kind is required.
pub fn Validate_ProjectRowRow(Body: &ProjectRowRow) -> Result<(), String> {
	if Body.Kind.trim().is_empty() {
		return Err(String::from("DeriveProjectRowRow: Kind is required"));
	}

	Ok(())
}

// Canonical DeriveProjectRowRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectRowRowKind,
	"DeriveProjectRowRow",
	ProjectRowRow,
	Columns = ["Define", "Env", "Default", "Kind"],
	Validate = Validate_ProjectRowRow
);

/// Canonical Container row for one ProjectRowRow.
pub type ProjectRowRowContainer = Carrier::Row<ProjectRowRowKind>;

impl ProjectRowRow {
	/// Wraps this ProjectRowRow row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectRowRowContainer {
		ProjectRowRowContainer::From_Body(
			format!("DeriveProjectRowRow:{}", self.Kind),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
