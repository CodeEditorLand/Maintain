//! # Derive::Command::Project::Contribution: one menu entry referencing a command
//!
//! ## What this is
//!
//! The menu, the command the entry references, and the group the entry sits in.
//!
//! ## Why it exists
//!
//! A menu contribution is not a command implementation. The pinned source
//! contains an entry whose `group` is `z_ConfirmClose` and whose `command.id` is
//! `workbench.action.toggleConfirmBeforeClose`; a text-based extractor that
//! takes the first literal reports the group as the command.
//!
//! ## What it refuses
//!
//! - A registration: this record never installs a handler.
//! - A guessed command: an entry without a resolvable `command.id` is
//!   unresolved, not invented.

use serde::{Deserialize, Serialize};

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
