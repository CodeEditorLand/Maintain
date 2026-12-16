//! # Derive::Track::Project::Domain: one domain as the dispatcher sees it
//!
//! ## What this is
//!
//! A domain's name, its order in the `Try!` sequence, the predicate forms its
//! `Matches` states, and the operations its `CreateEffect` implements.
//!
//! ## Why it exists
//!
//! Order is part of the behaviour: the first domain whose predicate accepts a
//! method wins, and a later domain with the right handler is unreachable. The
//! order therefore belongs in the record beside the predicate it interacts
//! with.
//!
//! ## What it refuses
//!
//! - A set: the order is a list, because precedence is the semantics.
//! - A merged operation list: implemented operations are the handler's, and the
//!   predicate's claims are separate.

use serde::{Deserialize, Serialize};

use super::Predicate;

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
