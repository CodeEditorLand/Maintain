//! # Derive::Channel::Project::Call: a variant used at a call site
//!
//! ## What this is
//!
//! One `SkyEvent::Enum::<Variant>.AsStr()` occurrence and the function that
//! contains it.
//!
//! ## Why it exists
//!
//! The table states the wire name; a call site states which variant an Element
//! actually emits. Joining the two is what turns the table into a route: the
//! function name says who emits, the variant says on which channel.
//!
//! ## What it refuses
//!
//! - A literal: the record exists because the call site does not spell one.
//! - A guessed owner: the function is the enclosing item, not a caller.

use serde::{Deserialize, Serialize};

/// One use of an event variant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The variant the call site names.
	pub Variant:String,

	/// The function that contains the call.
	pub Function:String,
}
