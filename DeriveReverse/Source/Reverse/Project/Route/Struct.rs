//! # DeriveReverse::Reverse::Project::Route::Struct: one emitted reverse route row.
//!
//! ## Contract
//!
//! - `ProjectRoute`: one emitted reverse route row.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Project::Route`; the parent module
//!   owns the shared contract.

/// One emitted reverse route row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectRoute {
	/// The Mountain/Sky wire key.
	pub Key: String,

	/// `Notification` or `Request`.
	pub Kind: String,

	/// The ext-host proxy shape.
	pub Shape: String,

	/// The ext-host proxy method.
	pub Proxy: String,

	/// The ext-host shape family (`ExtHost` removed from the first shape).
	pub Family: String,

	/// The hand-table handler identity (`Reverse.ts#<Key>`).
	#[serde(rename = "HandlerID")]
	pub HandlerID: String,

	/// The derivation source: `Mountain:<file>`, `Policy:LegacyAlias` or
	/// `HandTable`.
	pub Source: String,

	/// The ext-host method parameter names decoded from the Rest protocol
	/// signature, in declaration order. Empty when the signature is
	/// unavailable or the route binds a dynamic shape/proxy union.
	#[serde(default)]
	pub Parameters: Vec<String>,

	/// The DTO codec name per parameter, aligned with `Parameters`. `Value`
	/// binds the positional/named payload value, `Token` supplies the shared
	/// cancellation-token stub, and the remaining names select an existing
	/// payload codec (SCM handle, history id/parent/refs, required path).
	#[serde(default)]
	pub Codecs: Vec<String>,

	/// The derived transparent marshalling mode: `Arguments` binds positional
	/// or named payload values by parameter, `Single` accepts one
	/// non-primitive payload argument as the whole DTO, `Codec` decodes
	/// through the named DTO codecs, `Dynamic` marks a selector shape/proxy
	/// union that only a hand handler can route, and `Unresolved` marks a
	/// signature absent from the Rest protocol facts (the route stays
	/// hand-handled).
	#[serde(default)]
	pub Mode: String,
}

/// Validates one ProjectRoute row: Key is required.
pub fn Validate_ProjectRoute(Body: &ProjectRoute) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from("DeriveReverseProjectRoute: Key is required"));
	}

	Ok(())
}

// Canonical DeriveReverseProjectRoute Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectRouteKind,
	"DeriveReverseProjectRoute",
	ProjectRoute,
	Columns = [
		"Key",
		"Kind",
		"Shape",
		"Proxy",
		"Family",
		"HandlerID",
		"Source",
		"Parameters",
		"Codecs",
		"Mode"
	],
	Validate = Validate_ProjectRoute
);

/// Canonical Container row for one ProjectRoute.
pub type ProjectRouteContainer = Carrier::Row<ProjectRouteKind>;

impl ProjectRoute {
	/// Wraps this ProjectRoute row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectRouteContainer {
		ProjectRouteContainer::From_Body(
			format!("DeriveReverseProjectRoute:{}", self.Key),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
