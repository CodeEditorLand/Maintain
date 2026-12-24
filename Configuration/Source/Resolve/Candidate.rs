//! # Resolve::Candidate: one ranked candidate
//!
//! ## Contract
//!
//! - `Struct`: one ranked candidate: `ID`, `Symbol`, `Module` and
//!   `Dependents`.
//!
//! ## Limits
//!
//! - A plain data shape; `Fn::Fn` ranks it.

/// One ranked candidate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The fact's own key.
	pub ID:String,

	/// The symbol the service is exposed as.
	pub Symbol:String,

	/// The module that declares the service.
	pub Module:String,

	/// How many services depend on this one.
	pub Dependents:usize,
}
