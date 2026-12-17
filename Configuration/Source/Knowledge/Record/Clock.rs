//! # Knowledge::Record::Clock: which round ran, over which input, to which state
//!
//! ## What this is
//!
//! One record per store: the round number, the input the round consumed, and
//! the hash of the state it left behind.
//!
//! ## Why it exists
//!
//! The build is an automaton: every round reads the store, produces what
//! changed, and stops when the state stops moving. That needs two things the
//! other records cannot provide - a round counter, and the hash that says
//! "nothing moved".
//!
//! ## What it refuses
//!
//! - A round without an input digest: a round that cannot name what it consumed
//!   cannot be replayed, and a replay is the only proof the loop is a function.
//! - A state hash without a round: a hash with no position in the sequence
//!   cannot distinguish convergence from oscillation, which are different
//!   outcomes.

use serde::{Deserialize, Serialize};

use crate::Identity::Canonical;

/// The record schema this module writes.
pub const Schema:&str = "Land.Knowledge.Clock/0";

/// One round of the automaton.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Schema:String,

	/// Which round this is, counting from one.
	pub Round:u64,

	/// The digest of the input the round consumed, or empty when it consumed
	/// none.
	pub Input:String,

	/// The hash of the state the round left behind.
	pub State:String,

	/// How many rounds ran before the state stopped moving.
	pub Settled:u64,
}

impl Canonical::sealed::Sealed for Type {}

impl Canonical::Value for Type {}
