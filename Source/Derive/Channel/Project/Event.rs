//! # Derive::Channel::Project: one event and its wire name
//!
//! ## What this is
//!
//! A variant identifier and the string it is transported as.
//!
//! ## Why it exists
//!
//! The pair is the fact a bindback needs on both ends: Mountain emits the
//! variant, Sky listens for the string. Holding them together means a route can
//! be checked against the table instead of against a second literal.
//!
//! ## What it refuses
//!
//! - A pattern: the wire name is exact, not a prefix or a regex.
//! - A renamed variant: the record keeps the source's spelling.

use serde::{Deserialize, Serialize};

/// One event variant and its wire string.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The variant identifier, as the table spells it.
	pub Variant:String,

	/// The wire string the variant is transported as.
	pub Wire:String,
}
