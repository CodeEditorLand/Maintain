//! # Derive::IPC::Project::Parameter: one argument, in the source's own words
//!
//! ## Contract
//!
//! - `Parameter`: one argument's `Index`, its `Type` as the annotation writes
//!   it, and whether the call must supply it (`Required`).
//! - `MUST` keep the annotation text verbatim and the argument position in
//!   `Index` (mechanism: `String` and `u32` fields).
//!
//! ## Limits
//!
//! - Does not record a default value; `Required` reflects only the source's
//!   optional marker.
//! - Does not record a parameter name.

use serde::{Deserialize, Serialize};

/// One parameter of a protocol operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parameter {

	/// Its position in the argument list.
	pub Index:u32,

	/// Its type, exactly as the annotation writes it.
	pub Type:String,

	/// Whether the caller must supply it.
	pub Required:bool,
}
