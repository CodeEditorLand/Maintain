//! # Derive::Command::Project::Registration: one installed command
//!
//! ## Contract
//!
//! - `Struct`: one installed command registration: `Kind` (`Command` or
//!   `Alias`), the `Command` identity, and the forwarding `Detail` for an
//!   alias.
//! - `MUST` keep duplicate occurrences as separate records (mechanism: one
//!   `Struct` per call site in `Extraction`).
//! - Refuses a handler body: the record states what was installed, not what it
//!   does (mechanism: type has no body field).
//!
//! ## Limits
//!
//! - Does not merge duplicate registrations.
//! - Does not verify that `Command` exists.

/// One command registration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {

	/// The registration kind: `Command` or `Alias`.
	pub Kind:String,

	/// The command identity that was installed.
	pub Command:String,

	/// The forwarding target, for an alias.
	pub Detail:Option<String>,
}

use serde::{Deserialize, Serialize};
