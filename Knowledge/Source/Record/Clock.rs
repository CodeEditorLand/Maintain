//! # Knowledge::Record::Clock: which round ran, over which input, to which state
//!
//! ## Contract
//!
//! - `RecordClock`: one record per store: round number, input digest, state
//!   hash and settled count.
//! - `Schema::Const`: the record schema this module writes.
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
//!
//! Schema index: this file declares its children and owns `RecordClock`.

#[path = "Clock/ImplCanonicalSealed.rs"]
pub mod ImplCanonicalSealed;

#[path = "Clock/ImplCanonicalValue.rs"]
pub mod ImplCanonicalValue;

#[path = "Clock/Schema.rs"]
pub mod Schema;

/// One round of the automaton.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordClock {
	/// The record schema this module writes.
	pub Schema: String,

	/// Which round this is, counting from one.
	pub Round: u64,

	/// The digest of the input the round consumed, or empty when it consumed
	/// none.
	pub Input: String,

	/// The hash of the state the round left behind.
	pub State: String,

	/// How many rounds ran before the state stopped moving.
	pub Settled: u64,
}

/// Validates one Type row: Schema is required.
pub fn Validate_Type(Body: &RecordClock) -> Result<(), String> {
	if Body.Schema.trim().is_empty() {
		return Err(String::from("KnowledgeType: Schema is required"));
	}

	Ok(())
}

// Canonical KnowledgeType Container kind (`Body = Type`).
Carrier::Define_Container_Kind!(
	TypeKind,
	"KnowledgeType",
	RecordClock,
	Columns = ["Schema", "Round", "Input", "State", "Settled"],
	Validate = Validate_Type
);

/// Canonical Container row for one Type.
pub type TypeContainer = Carrier::Row<TypeKind>;

impl RecordClock {
	/// Wraps this Type row as one canonical Container row.
	pub fn As_Container(&self) -> TypeContainer {
		TypeContainer::From_Body(
			format!("KnowledgeType:{}", self.Schema),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
