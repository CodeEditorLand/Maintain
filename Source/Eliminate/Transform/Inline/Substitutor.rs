//! # Eliminate::Transform::Inline::Substitutor: the replacement visitor
//!
//! ## What this is
//!
//! The `VisitMut` visitor that swaps one identifier for one expression,
//! wraps the expression in parentheses when it lands in a binary operand
//! position, and stops after the first swap.
//!
//! ## Why it exists
//!
//! `Y * X` with `X = A + B` must become `Y * (A + B)`, not `Y * A + B`.
//! Precedence is the reason the position is tracked, and the single stop is
//! the reason the caller's count of one is enough. A macro's token stream is
//! visited too, because `json!({ "k": X })` reads `X` without an expression
//! node.
//!
//! ## What it refuses
//!
//! - A second swap: the visitor returns once `Substituted` is set.
//! - A missed macro statement: `StmtMacro` is visited as well.
//! - A shadowed read: an inner block or closure that re-declares the name is
//!   skipped.
//! - A precedence bug: a binary, range, closure or cast operand is wrapped.
//!
//! Implementation detail: `IsTargetIdentifier`, `NeedsParen`,
//! `ExprToTokenStream`, `SubstituteInTokenStream`, `BlockShadowsTarget` and
//! `ClosureParamShadows` are the checks this visitor alone calls.

use proc_macro2::{Group, TokenStream, TokenTree};
use quote::ToTokens;
use syn::{
	Expr,
	Stmt,
	visit_mut::{VisitMut, visit_expr_mut},
};

/// The visitor that replaces one identifier with one expression.
pub(super) struct Struct<'a> {
	/// The identifier to replace.
	pub(super) Target:&'a str,

	/// The expression that replaces it.
	pub(super) Replacement:&'a Expr,

	/// True once the replacement has happened.
	pub(super) Substituted:bool,

	/// True when the current position is a direct operand of a binary or
	/// unary expression, which decides whether the replacement is wrapped.
	pub(super) InBinaryOperandPosition:bool,
}

impl<'a> VisitMut for Struct<'a> {
	fn visit_expr_mut(&mut self, Node:&mut Expr) {
		match self.Substituted {
			true => return,

			false => {},
		}

		match IsTargetIdentifier(Node, self.Target) {
			true => {
				let NeedsWrapping = self.InBinaryOperandPosition
					&& NeedsParen(self.Replacement);

				*Node = match NeedsWrapping {
					true => {
						Expr::Paren(syn::ExprParen {
							attrs:vec![],

							paren_token:Default::default(),

							expr:Box::new(self.Replacement.clone()),
						})
					},

					false => self.Replacement.clone(),
				};

				self.Substituted = true;

				return;
			},

			false => {},
		}

		// Propagate the binary-operand context to the children.
		match Node {
			Expr::Binary(Binary) => {
				let Saved = self.InBinaryOperandPosition;

				self.InBinaryOperandPosition = true;

				self.visit_expr_mut(&mut Binary.left);

				match self.Substituted {
					true => {},

					false => self.visit_expr_mut(&mut Binary.right),
				}

				self.InBinaryOperandPosition = Saved;
			},

			Expr::Unary(Unary) => {
				let Saved = self.InBinaryOperandPosition;

				self.InBinaryOperandPosition = true;

				self.visit_expr_mut(&mut Unary.expr);

				self.InBinaryOperandPosition = Saved;
			},

			_ => {
				let Saved = self.InBinaryOperandPosition;

				self.InBinaryOperandPosition = false;

				visit_expr_mut(self, Node);

				self.InBinaryOperandPosition = Saved;
			},
		}
	}

	/// Substitute inside a macro's token stream. The default visit does not
	/// descend into `Macro::tokens`.
	fn visit_expr_macro_mut(&mut self, Node:&mut syn::ExprMacro) {
		match self.Substituted {
			true => return,

			false => {},
		}

		let Replacement = ExprToTokenStream(self.Replacement);

		let (Tokens, Found) = SubstituteInTokenStream(
			Node.mac.tokens.clone(),
			self.Target,
			&Replacement,
		);

		match Found {
			true => {
				Node.mac.tokens = Tokens;

				self.Substituted = true;
			},

			false => {},
		}
	}

	/// A top-level macro statement is never routed through the expression
	/// visitor, so the same substitution is mirrored here.
	fn visit_stmt_macro_mut(&mut self, Node:&mut syn::StmtMacro) {
		match self.Substituted {
			true => return,

			false => {},
		}

		let Replacement = ExprToTokenStream(self.Replacement);

		let (Tokens, Found) = SubstituteInTokenStream(
			Node.mac.tokens.clone(),
			self.Target,
			&Replacement,
		);

		match Found {
			true => {
				Node.mac.tokens = Tokens;

				self.Substituted = true;
			},

			false => {},
		}
	}

	// Skip an inner block that shadows the target, mirroring the count.
	fn visit_block_mut(&mut self, Block:&mut syn::Block) {
		match BlockShadowsTarget(&Block.stmts, self.Target) {
			true => {},

			false => syn::visit_mut::visit_block_mut(self, Block),
		}
	}

	// Skip a closure whose parameter shadows the target.
	fn visit_expr_closure_mut(&mut self, Node:&mut syn::ExprClosure) {
		match ClosureParamShadows(Node, self.Target) {
			true => {},

			false => syn::visit_mut::visit_expr_closure_mut(self, Node),
		}
	}
}

/// The token stream an expression renders to.
fn ExprToTokenStream(E:&Expr) -> TokenStream {
	let mut Tokens = TokenStream::new();

	E.to_tokens(&mut Tokens);

	Tokens
}

/// Replace the first matching identifier token, descending into groups.
fn SubstituteInTokenStream(
	Tokens:TokenStream,

	Target:&str,

	Replacement:&TokenStream,
) -> (TokenStream, bool) {
	let mut Result:Vec<TokenTree> = Vec::new();

	let mut Found = false;

	for Tree in Tokens {
		match Found {
			true => {
				Result.push(Tree);

				continue;
			},

			false => {},
		}

		match Tree {
			TokenTree::Identifier(ref Identifier) if Identifier == Target => {
				Result.extend(Replacement.clone());

				Found = true;
			},

			TokenTree::Group(Group) => {
				let (Stream, Inner) = SubstituteInTokenStream(
					Group.stream(),
					Target,
					Replacement,
				);

				match Inner {
					true => Found = true,

					false => {},
				}

				Result.push(TokenTree::Group(proc_macro2::Group::new(
					Group.delimiter(),
					Stream,
				)));
			},

			Other => Result.push(Other),
		}
	}

	(Result.into_iter().collect(), Found)
}

/// Whether the expression is a bare path naming the target.
fn IsTargetIdentifier(E:&Expr, Target:&str) -> bool {
	match E {
		Expr::Path(Path) => {
			match Path.qself.is_none() {
				true => {
					match Path.path.get_ident() {
						Some(Identifier) => Identifier == Target,

						None => false,
					}
				},

				false => false,
			}
		},

		_ => false,
	}
}

/// Whether the expression must be wrapped when it becomes an operand.
fn NeedsParen(E:&Expr) -> bool {
	matches!(
		E,
		Expr::Binary(_) | Expr::Range(_) | Expr::Closure(_) | Expr::Cast(_)
	)
}

/// Whether any statement re-declares the target.
fn BlockShadowsTarget(Stmts:&[Stmt], Target:&str) -> bool {
	Stmts.iter().any(|Statement| {
		match Statement {
			Stmt::Local(Local) => {
				match &Local.pat {
					syn::Pat::Identifier(Identifier) => Identifier.ident == Target,

					_ => false,
				}
			},

			_ => false,
		}
	})
}

/// Whether a closure parameter re-declares the target.
fn ClosureParamShadows(Closure:&syn::ExprClosure, Target:&str) -> bool {
	Closure.inputs.iter().any(|Input| {
		match Input {
			syn::Pat::Identifier(Identifier) => Identifier.ident == Target,

			_ => false,
		}
	})
}
