//! # Derive::Implementation::Record::State::StateRow: One state of the implementation-state machine.
//!
//! ## Contract
//!
//! - `Struct`: One state of the implementation-state machine.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::State`; the parent module
//!   owns the shared contract.

/// One state of the implementation-state machine.
#[derive(Clone, Serialize)]
pub struct Struct {

	/// The state name.
	pub Name:String,

	/// What the state means for one row.
	pub Meaning:String,
}

use serde::{Deserialize, Serialize};
