//! # Knowledge::Round::Outcome: how one run ended
//!
//! ## Contract
//!
//! - `Struct`: rounds that ran, whether the run converged or oscillated, and
//!   the state hash it ended on.
//! - `Display`: renders the outcome as `converged|oscillated|unsettled after N
//!   round(s), state ...`.
//!
//! ## Limits
//!
//! - Does not interpret the state hash; equality is `String` equality.
//!
//! Schema index: `Outcome` declares its struct and its `Display`
//! implementation.

#[path = "Outcome/ImplDisplay.rs"]
pub mod ImplDisplay;

/// How one run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Rounds that actually ran.
	pub Rounds:u64,

	/// True when a round left the state unchanged.
	pub Converged:bool,

	/// True when a state hash repeated an earlier round's, which is a cycle.
	pub Oscillated:bool,

	/// The state hash the run ended on.
	pub State:String,
}
