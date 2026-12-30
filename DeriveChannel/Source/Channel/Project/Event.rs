//! # DeriveChannel::Channel::Project::Event: one event and its wire name
//!
//! ## Contract
//!
//! - `Struct`: one event variant and the exact wire string it is transported
//!   as.
//! - `MUST NOT` interpret `Wire` as a pattern: it is the exact wire name
//!   (mechanism: exact `String` equality at consumers).
//!
//! ## Limits
//!
//! - Does not validate that `Wire` is a pattern-free literal or that `Variant`
//!   keeps the source spelling; both are plain `String` fields.

/// One event variant and its wire string.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The variant identifier, as the table spells it.
	pub Variant:String,

	/// The wire string the variant is transported as.
	pub Wire:String,
}

use serde::{Deserialize, Serialize};
