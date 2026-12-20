//! # Eliminate::Transform::Splice: whether one read may receive this initialiser
//!
//! ## Contract
//!
//! - `Fn(Initializer:&Expr, Use:&Stmt, Found:&Find::Struct) -> bool`: whether
//!   the initialiser may be spliced at the read `Found` located in `Use`.
//! - `MUST` allow only a literal or a bare path inside a macro token stream:
//!   the macro's own expansion decides how it borrows or captures the value
//!   (mechanism: `Found.Macro` match).
//! - `MUST` refuse an impure initialiser in a borrowing position: its
//!   temporary would drop before the borrow ends (mechanism: `Found.Borrow`
//!   match).
//! - `MUST` refuse an impure initialiser in a statement that awaits: the
//!   temporary would live across the await point (mechanism: `Awaiting`).
//! - `MUST` refuse an initialiser whose free variables also appear in `Use`:
//!   the spliced text would share the statement with another read of the same
//!   value, and a call that borrows or moves it conflicts with that read
//!   (mechanism: `Live::Collides`).
//!
//! ## Limits
//!
//! - Reads the statement's syntax only; a collision between two distinct
//!   values that share a spelling in different scopes is refused
//!   conservatively.
//! - Does not check the position's wrap rule; `Find` carries that.
//! - Does not type-check, so a borrow conflict that shares no identifier
//!   (`self.field` vs `self`) is not seen.
//!
//! Because: the AST rewriter and the byte-preserving splice must accept the
//! same reads, so the decision is one predicate over `Find`'s answer.

use syn::{
	Expr,
	Stmt,
	visit::{self, Visit},
};

use super::{Find, Live, Safe};

/// Whether the initialiser may be spliced at the read.
pub fn Fn(Initializer:&Expr, Use:&Stmt, Found:&Find::Struct) -> bool {
	match Found.Macro {
		true => {
			match matches!(Initializer, Expr::Lit(_) | Expr::Path(_)) {
				true => {},

				false => return false,
			}
		},

		false => {},
	}

	match Found.Borrow && !Safe::Pure(Initializer) {
		true => return false,

		false => {},
	}

	match !Safe::Pure(Initializer) && Awaiting(Use) {
		true => return false,

		false => {},
	}

	match Live::Collides(Initializer, Use) {
		true => return false,

		false => {},
	}

	true
}

/// Whether the statement contains an `await`.
fn Awaiting(Use:&Stmt) -> bool {
	let mut Detector = AwaitDetector { Found:false };

	Detector.visit_stmt(Use);

	Detector.Found
}

/// The visitor that notices an `await` anywhere in a statement.
struct AwaitDetector {
	/// True once an `await` expression has been seen.
	Found:bool,
}

impl<'ast> Visit<'ast> for AwaitDetector {
	fn visit_expr_await(&mut self, Node:&'ast syn::ExprAwait) {
		self.Found = true;

		visit::visit_expr_await(self, Node);
	}
}
