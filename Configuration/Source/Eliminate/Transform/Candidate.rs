//! # Eliminate::Transform::Candidate: a binding worth considering
//!
//! ## What this is
//!
//! One `let` binding that passed the structural filter: its name, where it
//! sits in the block, and a clone of its initialiser.
//!
//! ## Why it exists
//!
//! The initialiser is cloned so the reader can hold it while the statement
//! list is mutated. The index is kept because the statement has to be
//! removed from the same list it was found in.
//!
//! ## What it refuses
//!
//! - A destructured pattern: only a plain identifier is a candidate.
//! - A `mut` or `ref` binding: the qualifier is not carried.
//! - A borrowed initialiser: the clone is owned.

/// A `let` binding that may be inlinable.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The identifier name, e.g. `URI`.
	pub Identifier:String,

	/// Index of this `Stmt::Local` within the block's statements.
	pub StmtIndex:usize,

	/// A clone of the initialiser expression.
	pub Initializer:syn::Expr,
}
