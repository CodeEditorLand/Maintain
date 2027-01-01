//! # DeriveSkyChannel::SkyChannel::Project::Listen: one Sky listener use
//!
//! ## Contract
//!
//! - `ProjectListen`: one listener use of a `sky://` channel: the wire name and
//!   the repository-relative file that uses it.
//! - `MUST` carry the exact wire name the listener call states or the
//!   `DefineSkyEvents!` table gives the `SkyEvent.<Variant>` reference
//!   (mechanism: `Name` field).
//!
//! ## Limits
//!
//! - Does not distinguish a `listen` registration from a `SkyEvent` reference;
//!   both are listener evidence and the consumer only needs the side.

/// One Sky listener use of a `sky://` channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectListen {
	/// The `sky://` wire name the use resolves to.
	pub Name: String,

	/// The source file the use was read from.
	pub File: String,
}

/// Validates one ProjectListen row: Name is required.
pub fn Validate_ProjectListen(Body: &ProjectListen) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"DeriveSkyChannelProjectListen: Name is required",
		));
	}

	Ok(())
}

// Canonical DeriveSkyChannelProjectListen Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectListenKind,
	"DeriveSkyChannelProjectListen",
	ProjectListen,
	Columns = ["Name", "File"],
	Validate = Validate_ProjectListen
);

/// Canonical Container row for one ProjectListen.
pub type ProjectListenContainer = Carrier::Row<ProjectListenKind>;

impl ProjectListen {
	/// Wraps this ProjectListen row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectListenContainer {
		ProjectListenContainer::From_Body(
			format!("DeriveSkyChannelProjectListen:{}", self.Name),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
