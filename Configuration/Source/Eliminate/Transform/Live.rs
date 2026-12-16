//! # Eliminate::Transform::Live: does every free variable survive
//!
//! ## What this is
//!
//! The second half of the safety question: every bare identifier the
//! initialiser reads is still live at the substitution site, so moving the
//! initialiser there cannot use a value that has already been moved.
//!
//! ## Why it exists
//!
//! `let Display = Path.clone();` is only safe while `Path` is still there.
//! If a statement between the declaration and the use consumes `Path`, the
//! clone must be computed where it is written. The check is deliberately
//! conservative: it tracks bare paths only, so it can keep a binding that
//! would have been safe, never inline one that would not compile.
//!
//! ## What it refuses
//!
//! - A qualified path: `a::b` is not tracked.
//! - A method receiver: `.foo()` is treated as a borrow.
//! - A reference: `&x` borrows, so it does not consume.
//! - A false inline: one move anywhere between the two sites keeps the binding.
//!
//! Implementation detail: `FreeIdentifierCollector`, `CollectFreeIdentifiers`,
//! `IsMovedInStmts` and `MoveDetector` are the two walks this file alone
//! performs.

use syn::{Expr, Stmt, visit::Visit};

/// Whether every free variable of the initialiser survives to the use site.
pub fn Fn(Initializer:&Expr, StmtsBetween:&[Stmt]) -> bool {
	let FreeVars = CollectFreeIdentifiers(Initializer);

	match FreeVars.is_empty() || StmtsBetween.is_empty() {
		true => return true,

		false => {},
	}

	for Name in &FreeVars {
		match IsMovedInStmts(Name, StmtsBetween) {
			true => return false,

			false => {},
		}
	}

	true
}

/// Whether the use statement moves none of the initialiser's free variables.
///
/// A statement evaluates its parts in source order; inlining an initialiser
/// that reads `X` into a struct literal whose earlier field already moved `X`
/// would read the moved value. The check refuses that inlining.
pub fn AtUse(Initializer:&Expr, Use:&Stmt) -> bool {
	let FreeVars = CollectFreeIdentifiers(Initializer);

	for Name in &FreeVars {
		match IsMovedInStmts(Name, std::slice::from_ref(Use)) {
			true => return false,

			false => {},
		}
	}

	true
}

/// The visitor that collects the bare identifiers an expression reads.
struct FreeIdentifierCollector {
	Identifiers:Vec<String>,
}

impl<'ast> Visit<'ast> for FreeIdentifierCollector {
	fn visit_expr_path(&mut self, Node:&'ast syn::ExprPath) {
		match Node.qself.is_none() {
			true => {
				match Node.path.get_ident() {
					Some(Identifier) => {
						let Name = Identifier.to_string();

						match self.Identifiers.contains(&Name) {
							true => {},

							false => self.Identifiers.push(Name),
						}
					},

					None => {},
				}
			},

			false => {},
		}
	}
}

/// Every bare identifier the expression reads, in visit order.
fn CollectFreeIdentifiers(E:&Expr) -> Vec<String> {
	let mut Collector = FreeIdentifierCollector { Identifiers:vec![] };

	Collector.visit_expr(E);

	Collector.Identifiers
}

/// Whether `Target` is consumed by value in any of the statements.
///
/// A bare path in a call argument, a struct field, an array element, a tuple
/// element, a return value or a `let` right-hand side transfers ownership.
fn IsMovedInStmts(Target:&str, Stmts:&[Stmt]) -> bool {
	for Statement in Stmts {
		let mut Detector = MoveDetector { Target, Found:false };

		Detector.visit_stmt(Statement);

		match Detector.Found {
			true => return true,

			false => {},
		}
	}

	false
}

/// The visitor that notices a by-value use of one identifier.
struct MoveDetector<'a> {
	Target:&'a str,

	Found:bool,
}

impl<'ast> Visit<'ast> for MoveDetector<'ast> {
	fn visit_expr_path(&mut self, Node:&'ast syn::ExprPath) {
		match self.Found {
			true => {},

			false => {
				match Node.qself.is_none() {
					true => {
						match Node.path.get_ident() {
							Some(Identifier) => {
								match Identifier == self.Target {
									true => self.Found = true,

									false => {},
								}
							},

							None => {},
						}
					},

					false => {},
				}
			},
		}
	}

	// `&Target` and `&mut Target` borrow rather than move.
	fn visit_expr_reference(&mut self, _Node:&'ast syn::ExprReference) {}

	// A method receiver is a borrow in almost every case, so the receiver is
	// skipped; the arguments are still visited by the default walk.
	fn visit_expr_method_call(&mut self, Node:&'ast syn::ExprMethodCall) {
		match self.Found {
			true => {},

			false => {
				for Argument in &Node.args {
					self.visit_expr(Argument);
				}
			},
		}
	}
}
