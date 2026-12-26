//! # Derive::Command::Project::Contribution: one menu command reference
//!
//! ## Contract
//!
//! - `Struct`: one menu entry naming its `Menu`, the referenced `Command` and
//!   the optional `Group` it is placed in.
//! - `MUST NOT` install a handler: the record has no handler field (mechanism:
//!   type).
//! - Refuses an entry without a resolvable `command.id`: `Extract` records it
//!   in `Extraction::Unresolved` rather than inventing a command (mechanism:
//!   `Extract`'s `Option`/`match`).
//!
//! ## Limits
//!
//! - Does not verify that the referenced command exists or is registered.
//! - Does not record a source span.

/// One menu contribution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {

	/// The menu the entry belongs to.
	pub Menu:String,

	/// The command the entry references.
	pub Command:String,

	/// The group the entry is placed in, when stated.
	pub Group:Option<String>,
}

use serde::{Deserialize, Serialize};
