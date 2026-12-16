//! # Eliminate::Transform::Safe: is this initialiser small and sound
//!
//! ## What this is
//!
//! The first half of the safety question: the initialiser's AST node count
//! does not exceed the ceiling, and it contains no `unsafe` block.
//!
//! ## Why it exists
//!
//! Moving an expression to its use site duplicates it if the site is reached
//! more than once, and an `unsafe` block moved out of the context that
//! justified it is a review failure. Both are checked before the count.
//!
//! ## What it refuses
//!
//! - An oversized expression: the node count is the ceiling's evidence.
//! - An `unsafe` block: the binding stays where the author put it.
//! - A heuristic rewrite: the count is every node the visitor reaches.
//!
//! Implementation detail: `NodeCounter`, `NodeCount`, `UnsafeDetector` and
//! `ContainsUnsafe` are the two walks this file alone performs.

use syn::{
	Expr,
	Stmt,
	visit::{Visit, visit_expr},
};

/// Whether the initialiser is small enough and free of `unsafe`.
pub fn Fn(E:&Expr, MaxSize:usize) -> bool {
	NodeCount(E) <= MaxSize && !ContainsUnsafe(E)
}

/// Whether an expression can move across a statement without changing what
/// runs or in what order.
///
/// Only expressions that read no call, no method, no macro, no index and no
/// block are pure; anything else stays where the author wrote it when the use
/// site is not the immediately following statement.
pub fn Pure(E:&Expr) -> bool {
	let mut Detector = EffectDetector { Pure:true };

	Detector.visit_expr(E);

	Detector.Pure
}

/// The visitor that refuses every expression form that can act or fail.
struct EffectDetector {
	Pure:bool,
}

impl<'ast> Visit<'ast> for EffectDetector {
	fn visit_expr(&mut self, Node:&'ast Expr) {
		match self.Pure {
			false => return,

			true => {},
		}

		match Node {
			Expr::Lit(_) | Expr::Path(_) => {},

			Expr::Field(Field) => self.visit_expr(&Field.base),

			Expr::Paren(Paren) => self.visit_expr(&Paren.expr),

			Expr::Reference(Reference) => self.visit_expr(&Reference.expr),

			Expr::Cast(Cast) => self.visit_expr(&Cast.expr),

			Expr::Unary(Unary) => self.visit_expr(&Unary.expr),

			Expr::Binary(Binary) => {
				self.visit_expr(&Binary.left);

				self.visit_expr(&Binary.right);
			},

			Expr::Tuple(Tuple) => {
				for Each in &Tuple.elems {
					self.visit_expr(Each);
				}
			},

			Expr::Array(Array) => {
				for Each in &Array.elems {
					self.visit_expr(Each);
				}
			},

			Expr::Repeat(Repeat) => {
				self.visit_expr(&Repeat.expr);

				self.visit_expr(&Repeat.len);
			},

			Expr::Range(Range) => {
				match &Range.start {
					Some(Each) => self.visit_expr(Each),

					None => {},
				}

				match &Range.end {
					Some(Each) => self.visit_expr(Each),

					None => {},
				}
			},

			Expr::Struct(Struct) => {
				for Field in &Struct.fields {
					self.visit_expr(&Field.expr);
				}

				match &Struct.rest {
					Some(Each) => self.visit_expr(Each),

					None => {},
				}
			},

			_ => self.Pure = false,
		}
	}
}

/// The visitor that counts every expression node.
struct NodeCounter {
	Count:usize,
}

impl<'ast> Visit<'ast> for NodeCounter {
	fn visit_expr(&mut self, Node:&'ast Expr) {
		self.Count += 1;

		visit_expr(self, Node);
	}
}

/// How many expression nodes the tree contains.
fn NodeCount(E:&Expr) -> usize {
	let mut Counter = NodeCounter { Count:0 };

	Counter.visit_expr(E);

	Counter.Count
}

/// The visitor that notices an `unsafe` block.
struct UnsafeDetector {
	Found:bool,
}

impl<'ast> Visit<'ast> for UnsafeDetector {
	fn visit_expr_unsafe(&mut self, _Node:&'ast syn::ExprUnsafe) {
		self.Found = true;
	}
}

/// Whether the tree contains an `unsafe` block.
fn ContainsUnsafe(E:&Expr) -> bool {
	let mut Detector = UnsafeDetector { Found:false };

	Detector.visit_expr(E);

	Detector.Found
}

#[cfg(test)]
mod Tests {

	use super::*;

	fn ParseExpr(Source:&str) -> Expr {
		syn::parse_str(Source).expect("parse expression")
	}

	fn ParseStmts(Source:&str) -> Vec<Stmt> {
		let File:syn::File = syn::parse_str(Source).expect("parse");

		match &File.items[0] {
			syn::Item::Fn(Found) => Found.block.stmts.clone(),

			_ => vec![],
		}
	}

	#[test]
	fn LiteralIsSafe() {
		assert!(Fn(&ParseExpr("42"), 100));
	}

	#[test]
	fn UnsafeBlockIsNotSafe() {
		assert!(!Fn(&ParseExpr("unsafe { *ptr }"), 100));
	}

	#[test]
	fn QuestionMarkIsSafe() {
		assert!(Fn(&ParseExpr("foo().map_err(|e| e)?"), 100));
	}

	#[test]
	fn AwaitIsSafe() {
		assert!(Fn(&ParseExpr("service.call().await"), 100));
	}

	#[test]
	fn ClosureIsSafe() {
		assert!(Fn(&ParseExpr("|| { 1 + 1 }"), 100));
	}

	#[test]
	fn StructLiteralIsSafe() {
		assert!(Fn(&ParseExpr("Opts { a: 1, b: 2 }"), 100));
	}

	#[test]
	fn MacroCallIsSafe() {
		assert!(Fn(&ParseExpr(r#"json!({ "key": val })"#), 100));
	}

	#[test]
	fn OversizedExprFails() {
		let Big = ParseExpr("a + b + c + d + e + f + g + h");

		assert!(!Fn(&Big, 5));
	}

	#[test]
	fn NodeCountLiteral() {
		assert_eq!(NodeCount(&ParseExpr("1")), 1);
	}

	#[test]
	fn NodeCountBinary() {
		assert_eq!(NodeCount(&ParseExpr("A + B")), 3);
	}

	#[test]
	fn NodeCountCall() {
		assert_eq!(NodeCount(&ParseExpr("f(A, B)")), 4);
	}

	#[test]
	fn FreeVarSafeWhenNoStmtsBetween() {
		// `var.clone()` with nothing between declaration and use is safe.
		assert!(crate::Eliminate::Transform::Live::Fn(
			&ParseExpr("var.clone()"),
			&[]
		));
	}

	#[test]
	fn FreeVarSafeWhenVarOnlyBorrowed() {
		// `&var` between the two is a borrow, not a move.
		let Between = ParseStmts("fn f() { let _r = &var; }");

		assert!(crate::Eliminate::Transform::Live::Fn(
			&ParseExpr("var.clone()"),
			&Between
		));
	}

	#[test]
	fn FreeVarUnsafeWhenMovedIntoCall() {
		// A function that takes `x` by value consumes it.
		let Between = ParseStmts("fn f() { g(var); }");

		assert!(!crate::Eliminate::Transform::Live::Fn(
			&ParseExpr("var.clone()"),
			&Between
		));
	}

	#[test]
	fn FreeVarUnsafeWhenMovedIntoStructField() {
		// A struct field shorthand moves the value it names.
		let Between = ParseStmts("fn f() { let _r = Foo { path }; }");

		assert!(!crate::Eliminate::Transform::Live::Fn(
			&ParseExpr("path.clone()"),
			&Between
		));
	}

	#[test]
	fn FreeVarSafeWhenDifferentVarMoved() {
		// A different variable moves; the one under test is untouched.
		let Between = ParseStmts("fn f() { let _r = Foo { other }; }");

		assert!(crate::Eliminate::Transform::Live::Fn(
			&ParseExpr("path.clone()"),
			&Between
		));
	}

	#[test]
	fn FreeVarUnsafeWhenMovedIntoRPCRequest() {
		// The request struct moves `path` before the log line reads it.
		let Between = ParseStmts(
			r#"fn f() {
                client
                    .get_file_info(Request::new(FileInfoRequest {
                        request_id,
                        path,
                    }))
                    .await;
            }"#,
		);

		assert!(!crate::Eliminate::Transform::Live::Fn(
			&ParseExpr("path.clone()"),
			&Between
		));
	}
}
