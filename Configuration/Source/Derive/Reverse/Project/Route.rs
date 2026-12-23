//! # Derive::Reverse::Project::Route: one reverse route row and one derived fact
//!
//! ## Contract
//!
//! - `Fact`: the derived parity fact (`Key`, `Kind`, `Shape`, `Proxy`) that
//!   `Codegen::Reverse` renders back into the generated `RouteFacts` section of
//!   `ReversePolicy.ts`.
//! - `Struct`: the emitted route row adding `Family`, `HandlerId` and `Source`
//!   to the fact fields.
//! - `MUST` keep the field names PascalCase because the generator serialises
//!   the row directly to the generated TypeScript manifest (mechanism: serde
//!   derives over these names).
//!
//! ## Limits
//!
//! - Does not validate itself; `Derive::Reverse::Fn` owns validation.
//! - Does not carry the route `Run` handler; the registry only emits metadata
//!   while `Protocol/Reverse.ts` keeps the handler behaviour.
//!
//! Because: the parity test compares the emitted metadata with the live hand
//! tables, so the fact and the row must name the same four fields.

use serde::{Deserialize, Serialize};

/// One derived reverse route fact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fact {
	/// The Mountain/Sky wire key.
	pub Key:String,

	/// `Notification` or `Request`.
	pub Kind:String,

	/// The ext-host proxy shape (a `|` union for a dynamic selector).
	pub Shape:String,

	/// The ext-host proxy method (a `|` union for a dynamic selector).
	pub Proxy:String,
}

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
	pub HandlerId:String,

	/// The derivation source: `Mountain:<file>`, `Policy:LegacyAlias` or
	/// `HandTable`.
	pub Source:String,
}
