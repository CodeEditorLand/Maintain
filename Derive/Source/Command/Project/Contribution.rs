//! # Derive::Command::Project::Contribution: one menu command reference
//!
//! ## Contract
//!
//! - `ProjectContribution`: one menu entry naming its `Menu`, the referenced
//!   `Command` and the optional `Group` it is placed in.
//! - `MUST NOT` install a handler: the record has no handler field (mechanism:
//!   type).
//! - Refuses an entry without a resolvable `command.id`: `Extract` records it
//!   in `Extraction::Unresolved` rather than inventing a command (mechanism:
//!   `Extract`'s `Option`/`match`).
//!
//! ## Limits
//!
//! - Does not verify that the referenced command exists or is registered.
//! - Does not record a source span.

/// One menu contribution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectContribution {
	/// The menu the entry belongs to.
	pub Menu: String,

	/// The command the entry references.
	pub Command: String,

	/// The group the entry is placed in, when stated.
	pub Group: Option<String>,
}

/// Validates one ProjectContribution row: Command is required.
pub fn Validate_ProjectContribution(
	Body: &ProjectContribution,
) -> Result<(), String> {
	if Body.Command.trim().is_empty() {
		return Err(String::from(
			"DeriveProjectContribution: Command is required",
		));
	}

	Ok(())
}

// Canonical DeriveProjectContribution Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectContributionKind,
	"DeriveProjectContribution",
	ProjectContribution,
	Columns = ["Menu", "Command", "Group"],
	Validate = Validate_ProjectContribution
);

/// Canonical Container row for one ProjectContribution.
pub type ProjectContributionContainer = Carrier::Row<ProjectContributionKind>;

impl ProjectContribution {
	/// Wraps this ProjectContribution row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectContributionContainer {
		ProjectContributionContainer::From_Body(
			format!("DeriveProjectContribution:{}", self.Command),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
