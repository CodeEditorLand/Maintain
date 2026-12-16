//! # Eliminate::Transform::Paren: whether an initialiser needs wrapping
//!
//! ## What this is
//!
//! The precedence rule for an initialiser that lands as an operand: a
//! binary, range, closure, cast, or a block-like form (`match`, `if`,
//! `block`, `loop`, `while`, `for`, `unsafe`, `async`, `try`, `const`,
//! `let`, assignment) keeps its meaning only when parenthesised.
//!
//! ## Why it exists
//!
//! `Y * X` with `X = A + B` must become `Y * (A + B)`, not `Y * A + B`, and
//! `match x { ... } == y` must become `(match x { ... }) == y`, not a parse
//! error. Both the AST rewriter and the byte-preserving splice ask the same
//! question, so the answer is stated once.
//!
//! ## What it refuses
//!
//! - A guessed precedence: only the forms that change meaning are wrapped.
//! - A position check: the caller decides whether the read sits in an operand
//!   position.

use syn::Expr;

/// Whether the expression must be parenthesised when it becomes an operand.
pub fn Needs(E:&Expr) -> bool {
	matches!(
		E,
		Expr::Binary(_)
			| Expr::Range(_)
			| Expr::Closure(_)
			| Expr::Cast(_)
			| Expr::Unary(_)
			| Expr::Reference(_)
			| Expr::Match(_)
			| Expr::If(_)
			| Expr::Block(_)
			| Expr::Loop(_)
			| Expr::While(_)
			| Expr::ForLoop(_)
			| Expr::Unsafe(_)
			| Expr::Async(_)
			| Expr::TryBlock(_)
			| Expr::Const(_)
			| Expr::Let(_)
			| Expr::Assign(_)
	)
}
