//! # DeriveChannel::Channel::Project::Relay: a channel forwarded to a DOM event
//!
//! ## Contract
//!
//! - `ProjectRelay`: one relay pair: the Tauri event channel `Source` and the
//!   DOM event `Target` it is re-dispatched as.
//! - `MUST NOT` represent a request-completing handler: a relay is a forward
//!   (mechanism: type has no handler or request field).
//!
//! ## Limits
//!
//! - Does not verify that `Target` was read from the table rather than
//!   inferred; `Extract::Relay::Fn` reads top-level array pairs.
//! - Does not represent a registration or a handler.

/// One channel relay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectRelay {
	/// The Tauri event channel.
	pub Source: String,

	/// The DOM event it is forwarded to.
	pub Target: String,
}

/// Validates one ProjectRelay row: Source is required.
pub fn Validate_ProjectRelay(Body: &ProjectRelay) -> Result<(), String> {
	if Body.Source.trim().is_empty() {
		return Err(String::from(
			"DeriveChannelProjectRelay: Source is required",
		));
	}

	Ok(())
}

// Canonical DeriveChannelProjectRelay Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectRelayKind,
	"DeriveChannelProjectRelay",
	ProjectRelay,
	Columns = ["Source", "Target"],
	Validate = Validate_ProjectRelay
);

/// Canonical Container row for one ProjectRelay.
pub type ProjectRelayContainer = Carrier::Row<ProjectRelayKind>;

impl ProjectRelay {
	/// Wraps this ProjectRelay row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectRelayContainer {
		ProjectRelayContainer::From_Body(
			format!("DeriveChannelProjectRelay:{}", self.Source),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
