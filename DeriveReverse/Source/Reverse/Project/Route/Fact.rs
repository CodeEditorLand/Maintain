//! # DeriveReverse::Reverse::Project::Route::Fact: one derived reverse route fact.
//!
//! ## Contract
//!
//! - `RouteFact`: one derived reverse route fact.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Project::Route`; the parent module
//!   owns the shared contract.

/// One derived reverse route fact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteFact {
	/// The Mountain/Sky wire key.
	pub Key: String,

	/// `Notification` or `Request`.
	pub Kind: String,

	/// The ext-host proxy shape (a `|` union for a dynamic selector).
	pub Shape: String,

	/// The ext-host proxy method (a `|` union for a dynamic selector).
	pub Proxy: String,
}

/// Validates one RouteFact row: Key is required.
pub fn Validate_RouteFact(Body: &RouteFact) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from("DeriveReverseRouteFact: Key is required"));
	}

	Ok(())
}

// Canonical DeriveReverseRouteFact Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RouteFactKind,
	"DeriveReverseRouteFact",
	RouteFact,
	Columns = ["Key", "Kind", "Shape", "Proxy"],
	Validate = Validate_RouteFact
);

/// Canonical Container row for one RouteFact.
pub type RouteFactContainer = Carrier::Row<RouteFactKind>;

impl RouteFact {
	/// Wraps this RouteFact row as one canonical Container row.
	pub fn As_Container(&self) -> RouteFactContainer {
		RouteFactContainer::From_Body(
			format!("DeriveReverseRouteFact:{}", self.Key),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
