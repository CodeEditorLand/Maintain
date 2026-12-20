//! # Eliminate::Transform::Splice: whether one read may receive this initialiser
//!
//! ## Contract
//!
//! - `Fn(Initializer:&Expr, Use:&Stmt, Found:&Find::Struct, Typed:bool) ->
//!   bool`: whether the initialiser may be spliced at the read `Found` located
//!   in `Use`; `Typed` is true when the binding carried a type annotation.
//! - `MUST` allow only a literal or a bare path inside a macro token stream
//!   unless the macro is an expression macro (`MacroAllowed`) and the read is
//!   evaluated first (mechanism: `Found.Macro` match, `First`).
//! - `MUST` refuse an impure initialiser unless the read is evaluated before
//!   any effectful expression in `Use` (mechanism: `First`).
//! - `MUST` refuse an impure initialiser in a borrowing position when the
//!   statement's value can carry the borrow out of the statement (mechanism:
//!   `Found.Borrow` and `Escapes`).
//! - `MUST` refuse an initialiser whose free variables also appear in `Use`:
//!   the spliced text would share the statement with another read of the same
//!   value, and a call that borrows or moves it conflicts with that read
//!   (mechanism: `Live::Collides`).
//! - `MUST` refuse a typed binding used as a format capture: a typed block
//!   cannot be interpolated into `{Name}` (mechanism: `Typed &&
//!   Found.Literal`).
//!
//! ## Limits
//!
//! - Reads the statement's syntax only; a collision between two distinct values
//!   that share a spelling in different scopes is refused conservatively.
//! - Treats a call to an allowlisted method (`PureMethod`) as effect-free; a
//!   user impl that logs inside `clone` or `to_string` is not seen.
//! - Does not type-check, so a borrow conflict that shares no identifier
//!   (`self.field` vs `self`) is not seen.
//!
//! Because: the AST rewriter and the byte-preserving splice must accept the
//! same reads, so the decision is one predicate over `Find`'s answer.

use syn::{
	Expr,
	Stmt,
	spanned::Spanned,
	visit::{self, Visit},
};

use super::{Find, Live, Safe};

/// Whether the initialiser may be spliced at the read.
pub fn Fn(
	Initializer:&Expr,

	Use:&Stmt,

	Found:&Find::Struct,

	Typed:bool,
) -> bool {
	match Typed && Found.Literal {
		true => return false,

		false => {},
	}

	let First = First(Use, Found.Span);

	match Found.Macro {
		true => {
			let Plain = matches!(Initializer, Expr::Lit(_) | Expr::Path(_));

			match Plain {
				true => {},

				false => {
					let Allowed = Found
						.MacroPath
						.as_deref()
						.map(MacroAllowed)
						.unwrap_or(false);

					match Allowed && First {
						true => {},

						false => return false,
					}
				},
			}
		},

		false => {
			match Safe::Pure(Initializer) {
				true => {},

				false => {
					match First {
						true => {},

						false => return false,
					}

					match Found.Borrow && Escapes(Use) {
						true => return false,

						false => {},
					}
				},
			}
		},
	}

	match Live::Collides(Initializer, Use) {
		true => return false,

		false => {},
	}

	true
}

/// Whether the read is evaluated before any effectful expression in `Use`:
/// no effectful expression ends before the read begins.
fn First(Use:&Stmt, Read:proc_macro2::Span) -> bool {
	let Start = Read.start();

	let mut Walker = Before { Found:false, Read:(Start.line, Start.column) };

	Walker.visit_stmt(Use);

	!Walker.Found
}

/// The visitor that notices an effectful expression before the read.
struct Before {
	/// True once an effectful expression ending before the read is seen.
	Found:bool,

	/// Line and column the read begins at.
	Read:(usize, usize),
}

impl<'ast> Visit<'ast> for Before {
	fn visit_expr(&mut self, Node:&'ast Expr) {
		match self.Found {
			true => return,

			false => {},
		}

		match Effectful(Node) {
			true => {
				let End = Node.span().end();

				match (End.line, End.column) <= self.Read {
					true => {
						self.Found = true;

						return;
					},

					false => {},
				}
			},

			false => {},
		}

		visit::visit_expr(self, Node);
	}
}

/// Whether evaluating the expression can have an observable effect or control
/// flow; a call to an allowlisted pure method or an expression macro is
/// treated as effect-free.
fn Effectful(E:&Expr) -> bool {
	match E {
		Expr::Call(_)
		| Expr::Await(_)
		| Expr::Index(_)
		| Expr::Try(_)
		| Expr::If(_)
		| Expr::Match(_)
		| Expr::Block(_)
		| Expr::Loop(_)
		| Expr::While(_)
		| Expr::ForLoop(_)
		| Expr::Unsafe(_)
		| Expr::Assign(_)
		| Expr::Return(_)
		| Expr::Break(_)
		| Expr::Continue(_)
		| Expr::Async(_)
		| Expr::Let(_) => true,

		Expr::MethodCall(Call) => !PureMethod(&Call.method.to_string()),

		Expr::Macro(Mac) => {
			!Mac.mac
				.path
				.segments
				.last()
				.map(|Each| MacroAllowed(&Each.ident.to_string()))
				.unwrap_or(false)
		},

		_ => false,
	}
}

/// Whether the statement's value can carry a borrow of the replacement out of
/// the statement: a `let` initialiser or a tail expression whose value is not
/// unit-like.
fn Escapes(Use:&Stmt) -> bool {
	match Use {
		Stmt::Local(_) => true,

		Stmt::Expr(Node, Semicolon) => {
			match Semicolon.is_some() {
				true => false,

				false => !UnitLike(Node),
			}
		},

		_ => false,
	}
}

/// Whether the expression's value is unit-like: a block ending in a
/// semicolon, an empty block, an empty tuple, or a `match`/`if` whose
/// branches are unit-like.
fn UnitLike(E:&Expr) -> bool {
	match E {
		Expr::Block(Block) => UnitLikeBlock(&Block.block),

		Expr::Tuple(Tuple) => Tuple.elems.is_empty(),

		Expr::Match(Match) => Match.arms.iter().all(|Arm| UnitLike(&Arm.body)),

		Expr::If(If) => {
			let Then = UnitLikeBlock(&If.then_branch);

			let Else = match &If.else_branch {
				Some((_, Else)) => UnitLike(Else),

				None => true,
			};

			Then && Else
		},

		Expr::Paren(Paren) => UnitLike(&Paren.expr),

		_ => false,
	}
}

/// Whether the block yields unit: empty or its last statement is a
/// semicolon-terminated expression or a unit-like expression.
fn UnitLikeBlock(Block:&syn::Block) -> bool {
	match Block.stmts.last() {
		None => true,

		Some(Stmt::Expr(Node, Semicolon)) => {
			match Semicolon.is_some() {
				true => true,

				false => UnitLike(Node),
			}
		},

		Some(Stmt::Macro(Mac)) => Mac.semi_token.is_some(),

		_ => false,
	}
}

/// Methods treated as effect-free: read-only or allocating standard methods.
fn PureMethod(Name:&str) -> bool {
	matches!(
		Name,
		"to_string"
			| "to_owned"
			| "clone"
			| "as_str"
			| "as_ref"
			| "as_mut"
			| "as_deref"
			| "len"
			| "is_empty"
			| "get"
			| "first"
			| "last"
			| "iter"
			| "into_iter"
			| "unwrap"
			| "unwrap_or"
			| "unwrap_or_default"
			| "unwrap_or_else"
			| "expect"
			| "map"
			| "map_err"
			| "and_then"
			| "or_else"
			| "or"
			| "find_map"
			| "collect"
			| "filter"
			| "filter_map"
			| "any"
			| "all"
			| "contains"
			| "starts_with"
			| "ends_with"
			| "trim"
			| "split"
			| "join"
			| "to_lowercase"
			| "to_uppercase"
	)
}

/// Macros whose token stream is ordinary expressions, so an impure initialiser
/// may be spliced there when it evaluates first.
fn MacroAllowed(Name:&str) -> bool {
	matches!(
		Name,
		"json"
			| "format"
			| "vec"
			| "matches"
			| "stringify"
			| "concat"
			| "print"
			| "println"
			| "eprint"
			| "eprintln"
			| "write"
			| "writeln"
			| "panic"
			| "assert"
			| "assert_eq"
			| "assert_ne"
			| "format_args"
	)
}
