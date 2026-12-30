//! # DeriveChannel::Channel::Project::Call: a variant used at a call site
//!
//! ## Contract
//!
//! - `Struct`: one `SkyEvent::Enum::<Variant>.AsStr()` call site, carrying the
//!   variant name and the enclosing function.
//! - `MUST NOT` store a wire string: the record exists because the call site
//!   does not spell one (mechanism: type has no wire field).
//! - Refuses a guessed owner: `Function` is the enclosing item, not a caller
//!   (mechanism: `Extract::Call::Fn` walks functions and methods only).
//!
//! ## Limits
//!
//! - Does not join the variant to a wire name; `Channel::Extract::Closure::Fn`
//!   owns that join.
//! - Does not record the call's span or arguments.

/// One use of an event variant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The variant the call site names.
	pub Variant:String,

	/// The function that contains the call.
	pub Function:String,
}

use serde::{Deserialize, Serialize};
