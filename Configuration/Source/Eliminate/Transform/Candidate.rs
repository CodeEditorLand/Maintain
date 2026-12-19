//! # Eliminate::Transform::Candidate: a binding worth considering
//!
//! ## Contract
//!
//! - `Struct`: one `let` binding that passed the structural filter: its
//!   `Identifier` name, the `StmtIndex` of its `Stmt::Local` in the block,
//!   and a cloned `Initializer`.
//! - `MUST` hold a plain identifier name, an index inside the block and an
//!   owned clone of the initialiser (mechanism: `Collect::Fn` builds the
//!   value only for a `Pat::Ident` with an initialiser).
//!
//! ## Limits
//!
//! - Carries no `mut`, `ref` or `@` subpattern qualifier and no type
//!   annotation; the structural filter refuses those bindings.
//! - Carries no span or reference into the block; the statement index is the
//!   only link back.
//!
//! Because: the initialiser is cloned so a reader can hold it while the
//! statement list is mutated, and the index locates the statement to remove.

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
