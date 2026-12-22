//! # Derive::IPC::Project::Outcome: what the call returns
//!
//! ## Contract
//!
//! - `Outcome`: one operation's result `Type` as the annotation writes it, and
//!   whether the declaration returns a promise (`Asynchronous`).
//! - `MUST NOT` lower the type: the annotation's text is the fact (mechanism:
//!   `String` field).
//!
//! ## Limits
//!
//! - Does not decide whether a particular consumer awaits the result;
//!   `Asynchronous` states the declaration only.

use serde::{Deserialize, Serialize};

/// What one protocol operation returns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {

	/// The result type, exactly as the annotation writes it.
	pub Type:String,

	/// Whether the declaration returns a promise.
	pub Asynchronous:bool,
}
