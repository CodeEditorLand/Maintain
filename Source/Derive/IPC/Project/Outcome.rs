//! # Derive::IPC::Project::Outcome: what the call returns
//!
//! ## What this is
//!
//! The result type as the annotation writes it, and whether the call is
//! asynchronous.
//!
//! ## Why it exists
//!
//! A projection that emits a synchronous call for an operation the source
//! declares as a promise is wrong in a way the compiler of the consumer cannot
//! see. The two facts belong in the record together.
//!
//! ## What it refuses
//!
//! - A lowered type: the annotation's text is the fact.
//! - An assumption about awaiting: `Asynchronous` states the declaration, not
//!   whether a particular consumer awaits it.

use serde::{Deserialize, Serialize};

/// What one protocol operation returns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
	/// The result type, exactly as the annotation writes it.
	pub Type:String,

	/// Whether the declaration returns a promise.
	pub Asynchronous:bool,
}
