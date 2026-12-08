//! # Derive::IPC::Project::Parameter: one argument, in the source's own words
//!
//! ## What this is
//!
//! A parameter's position, its type as the annotation writes it, and whether
//! the call must supply it.
//!
//! ## Why it exists
//!
//! Parameter order is the wire contract, and the type is what a consumer's
//! projection must accept. Carrying the annotation text rather than a lowered
//! type keeps a construct this vocabulary cannot name visible instead of
//! silently collapsing it.
//!
//! ## What it refuses
//!
//! - A default value: a parameter with one is still required by the wire; the
//!   record states the call contract, not the caller's convenience.
//! - A lowered name: the type is the source's spelling.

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
