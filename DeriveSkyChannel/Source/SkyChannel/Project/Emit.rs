//! # DeriveSkyChannel::SkyChannel::Project::Emit: one emitter call site
//!
//! ## Contract
//!
//! - `ProjectEmit`: one `sky://` provenance row: the channel wire name and the
//!   repository-relative file that emits it, declares its `EVENT` wire or
//!   resolves as a helper caller of an emitting module.
//! - `MUST` carry the exact wire literal from the call argument (mechanism:
//!   `Name` field).
//!
//! ## Limits
//!
//! - Does not carry the enclosing function or the call's position; a consumer
//!   that needs either reads the source again with a span-aware pass.

/// One emitter call site for a `sky://` channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectEmit {
	/// The `sky://` wire literal the call passes.
	pub Name: String,

	/// The source file the call site was read from.
	pub File: String,
}

/// Validates one ProjectEmit row: Name is required.
pub fn Validate_ProjectEmit(Body: &ProjectEmit) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"DeriveSkyChannelProjectEmit: Name is required",
		));
	}

	Ok(())
}

// Canonical DeriveSkyChannelProjectEmit Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectEmitKind,
	"DeriveSkyChannelProjectEmit",
	ProjectEmit,
	Columns = ["Name", "File"],
	Validate = Validate_ProjectEmit
);

/// Canonical Container row for one ProjectEmit.
pub type ProjectEmitContainer = Carrier::Row<ProjectEmitKind>;

impl ProjectEmit {
	/// Wraps this ProjectEmit row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectEmitContainer {
		ProjectEmitContainer::From_Body(
			format!("DeriveSkyChannelProjectEmit:{}", self.Name),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
