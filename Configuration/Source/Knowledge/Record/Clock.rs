//! # Knowledge::Record::Clock: which round ran, over which input, to which state
//!
//! ## Contract
//!
//! - `Type`: one record per store: round number, input digest, state hash and
//!   settled count.
//! - `MUST` record the round number counting from one.
//! - `MUST` record the digest of the input the round consumed, empty when it
//!   consumed none.
//! - `MUST` record the state hash the round left behind.
//!
//! ## Limits
//!
//! - Does not reject an empty `Input`, an empty `State` or a zero `Round`; the
//!   caller supplies them.
//! - Does not enforce that `Settled` equals `Round`.
//!
//! Because: the automaton needs a round counter and a state hash to tell
//! convergence from oscillation.

use serde::{Deserialize, Serialize};

use crate::Identity::Canonical;

/// The record schema this module writes.
pub const Schema:&str = "Land.Knowledge.Clock/0";

/// One round of the automaton.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {

	/// The record schema this module writes.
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
