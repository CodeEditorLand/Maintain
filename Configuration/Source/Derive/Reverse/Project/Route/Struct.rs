//! # Derive::Reverse::Project::Route::Struct: one emitted reverse route row.
//!
//! ## Contract
//!
//! - `Struct`: one emitted reverse route row.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Project::Route`; the parent module owns the
//!   shared contract.

/// One emitted reverse route row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {

	/// The Mountain/Sky wire key.
	pub Key:String,

	/// `Notification` or `Request`.
	pub Kind:String,

	/// The ext-host proxy shape.
	pub Shape:String,

	/// The ext-host proxy method.
	pub Proxy:String,

	/// The ext-host shape family (`ExtHost` removed from the first shape).
	pub Family:String,

	/// The hand-table handler identity (`Reverse.ts#<Key>`).
	#[serde(rename = "HandlerId")]
	pub HandlerID:String,

	/// The derivation source: `Mountain:<file>`, `Policy:LegacyAlias` or
	/// `HandTable`.
	pub Source:String,
}

use serde::{Deserialize, Serialize};
