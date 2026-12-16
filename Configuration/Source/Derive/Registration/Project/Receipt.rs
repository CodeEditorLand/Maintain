//! # Derive::Registration::Project::Receipt: what the extractor could not read
//!
//! ## What this is
//!
//! Counts for one pass: how many registration-shaped call sites were seen, how
//! many became records, and how many were left unread.
//!
//! ## Why it exists
//!
//! An extractor that silently drops what it cannot understand produces a
//! dependency graph that looks complete and is not. Recording the difference
//! makes "no registrations here" distinguishable from "I could not read these".
//!
//! ## What it refuses
//!
//! - A verdict: the receipt counts, it does not decide whether the gap matters.
//! - A guessed span: an unread site is counted, not attributed to a file.

use serde::{Deserialize, Serialize};

/// One extraction pass over one module.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// Call sites whose callee names a registration function.
	pub Candidate:u32,

	/// Sites that produced a record.
	pub Recognized:u32,

	/// Sites that named a registration but whose arguments could not be read.
	pub Unsupported:u32,
}
