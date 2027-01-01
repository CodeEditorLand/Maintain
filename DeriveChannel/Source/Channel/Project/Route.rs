//! # DeriveChannel::Channel::Project::Route: a variant joined to its wire name
//!
//! ## Contract
//!
//! - `ProjectRoute`: one emitted route joining `Variant`, the table's `Wire`
//!   string, and the emitting `Function`.
//! - `MUST` state emission only: the record has no listener field (mechanism:
//!   type).
//! - Refuses a guessed wire: a variant the table does not state yields no route
//!   (mechanism: `Channel::Extract::Closure::Fn`'s `Option`/`match`).
//!
//! ## Limits
//!
//! - Does not perform the join itself; `Channel::Extract::Closure::Fn` owns it.
//! - Does not verify the wire string beyond the table lookup.

/// One emitted route.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectRoute {
	/// The variant the emitter names.
	pub Variant: String,

	/// The wire string the table gives that variant.
	pub Wire: String,

	/// The function that emits it.
	pub Function: String,
}

/// Validates one ProjectRoute row: Variant is required.
pub fn Validate_ProjectRoute(Body: &ProjectRoute) -> Result<(), String> {
	if Body.Variant.trim().is_empty() {
		return Err(String::from(
			"DeriveChannelProjectRoute: Variant is required",
		));
	}

	Ok(())
}

// Canonical DeriveChannelProjectRoute Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectRouteKind,
	"DeriveChannelProjectRoute",
	ProjectRoute,
	Columns = ["Variant", "Wire", "Function"],
	Validate = Validate_ProjectRoute
);

/// Canonical Container row for one ProjectRoute.
pub type ProjectRouteContainer = Carrier::Row<ProjectRouteKind>;

impl ProjectRoute {
	/// Wraps this ProjectRoute row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectRouteContainer {
		ProjectRouteContainer::From_Body(
			format!("DeriveChannelProjectRoute:{}", self.Variant),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
