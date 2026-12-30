//! # DeriveChannel::Channel::Project::Route: a variant joined to its wire name
//!
//! ## Contract
//!
//! - `Struct`: one emitted route joining `Variant`, the table's `Wire` string,
//!   and the emitting `Function`.
//! - `MUST` state emission only: the record has no listener field (mechanism:
//!   type).
//! - Refuses a guessed wire: a variant the table does not state yields no route
//!   (mechanism: `Channel::Extract::Closure::Fn`'s `Option`/`match`).
//!
//! ## Limits
//!
//! - Does not perform the join itself; `Channel::Extract::Closure::Fn` owns it.
//! - Does not verify the wire string beyond the table lookup.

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

use serde::{Deserialize, Serialize};
