//! # DeriveChannel::Channel::Project::Predicate: one prefix served by a starts-with match
//!
//! ## Contract
//!
//! - `Struct`: one prefix string served by a `starts_with("<prefix>:")`
//!   predicate (`DispatchMatch.rs`) rather than a literal wire row.
//! - `MUST` keep the prefix verbatim from the `Route::Predicate` table
//!   (mechanism: plain `String` field).
//!
//! ## Limits
//!
//! - Does not expand the predicate to the wires it admits; the router's
//!   dispatch arms own that set.

/// One route prefix served by a starts-with predicate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The channel prefix the router matches with `starts_with`.
	pub Prefix:String,
}

use serde::{Deserialize, Serialize};
