//! # Derive::Command::Project::Registration: one installed command
//!
//! ## What this is
//!
//! The command identity a registrar installed, the kind of registration, and -
//! for an alias - the command it forwards to.
//!
//! ## Why it exists
//!
//! Registration identity is not the same as command identity: the same command
//! can be registered several times, and an alias is a registration that
//! forwards. Keeping the occurrence as its own record is what lets duplicates
//! stay distinct instead of collapsing into one name.
//!
//! ## What it refuses
//!
//! - A handler body: this record states what was installed, not what it does.
//! - A merged duplicate: two occurrences are two records.

use serde::{Deserialize, Serialize};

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
