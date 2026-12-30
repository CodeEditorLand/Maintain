//! # DeriveReverse::Reverse::Project::Protocol::Shape: one selected `ExtHost*` interface shape row
//!
//! ## Contract
//!
//! - `Struct`: one `ExtHost*` interface of the ext-host protocol module with
//!   its unique `$` method names in deterministic order.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Project::Protocol`; the parent module owns
//!   the shared contract.

/// One selected `ExtHost*` interface shape row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The interface name (`ExtHostXShape`).
	pub Name:String,

	/// The unique `$`-prefixed member names declared on the interface.
	pub Methods:Vec<String>,
}
