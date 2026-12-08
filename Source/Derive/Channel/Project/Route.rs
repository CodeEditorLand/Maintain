//! # Derive::Channel::Project::Route: a variant joined to its wire name
//!
//! ## What this is
//!
//! One emitted route: the variant a function uses, the wire string the table
//! gives it, and the function that emits it.
//!
//! ## Why it exists
//!
//! Neither half is a route. The table knows the string, the call site knows the
//! emitter, and only the join says "this function sends on this channel" -
//! which is the fact a bindback needs on both ends.
//!
//! ## What it refuses
//!
//! - A guessed wire: a variant the table does not state yields no route.
//! - A listener claim: this record is about emission only.

use serde::{Deserialize, Serialize};

/// One emitted route.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The variant the emitter names.
	pub Variant:String,

	/// The wire string the table gives that variant.
	pub Wire:String,

	/// The function that emits it.
	pub Function:String,
}
