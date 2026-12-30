//! # DeriveTrack::Track::Project::Domain: one domain as the dispatcher sees it
//!
//! ## Contract
//!
//! - `Struct`: one domain's `Name`, its `Order` in the `Try!` sequence from
//!   zero, the `Predicate` forms its `Matches` states, and the `Operation` its
//!   `CreateEffect` implements.
//! - `MUST` keep `Order` as a list position, not a set, because precedence is
//!   the semantics (mechanism: `Order:u32` field).
//!
//! ## Limits
//!
//! - Does not merge implemented operations into the predicate's claims.
//! - Does not record the file the domain was read from.
//!
//! Because: the first domain whose predicate accepts a method wins, and a
//! later domain with the right handler is unreachable.

/// One domain in the dispatcher.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The domain's module name.
	pub Name:String,

	/// Its position in the `Try!` sequence, from zero.
	pub Order:u32,

	/// The forms its `Matches` accepts.
	pub Predicate:Vec<Predicate::Enum>,

	/// The operations its `CreateEffect` implements.
	pub Operation:Vec<String>,
}

use serde::{Deserialize, Serialize};

use super::Predicate;
