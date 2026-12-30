//! # DeriveReverse::Reverse::Project::Derived::Struct: the reverse derivation outcome
//!
//! ## Contract
//!
//! - `Struct`: the emitted reverse route rows and the ExtHost protocol
//!   projection produced by one redb fact read.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Project::Derived`; the parent module owns
//!   the shared contract.

/// The reverse derivation outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The emitted reverse route rows, sorted by `Key` then `Kind`.
	pub Rows:Vec<Route::Struct::Struct>,

	/// The ExtHost proxy and interface shape projection selected from the same
	/// Rest fact rows.
	pub Protocol:Protocol::Struct::Struct,
}

use crate::Reverse::Project::{Protocol, Route};
