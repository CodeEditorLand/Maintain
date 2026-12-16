//! # Eliminate::Transform::Rewrite: the AST inliner
//!
//! ## What this is
//!
//! The `VisitMut` transformer that removes single-use bindings from a parsed
//! file: for every block, innermost first, it asks `Eligible` for the bindings
//! that may move, substitutes the first read of each into its initialiser,
//! and removes the declaration. A block is revisited until it yields nothing.
//!
//! ## Why it exists
//!
//! Rewriting the tree is the only way to reach a binding inside a nested
//! block without parsing the source twice. Removing one binding can make the
//! next one single-use, so a block has to be revisited after every removal,
//! and processing inner blocks first is what lets an inner removal expose an
//! outer one.
//!
//! ## What it refuses
//!
//! - A top-down visit: the inner block is processed first.
//! - A second substitute: the visitor stops after its first replacement.
//! - A silent success: the returned flag is the only signal anything moved.
//!
//! Implementation detail: `Substitute`, `Substitutor`,
//! `ExprToTokenStream`, `SubstituteInTokenStream` and `IsTargetIdentifier`
//! are the replacement walk this file alone performs.

use proc_macro2::{Group, TokenStream, TokenTree};
use quote::ToTokens;
use syn::{
	Expr,
	Stmt,
	visit_mut::{self, VisitMut},
};

use crate::Eliminate::Options;
use super::{
	Count,
	Eligible,
	Find::{Has_Top_Comma, Safe_Ident, Safe_Macro},
	Paren,
};

/// Remove every eligible binding from a parsed file, inner blocks first.
pub fn Fn(AST:&mut syn::File, Options:&Options::Struct) -> bool {
	let mut Rewriter = Struct { Options, Changed:false };

	syn::visit_mut::visit_file_mut(&mut Rewriter, AST);

	Rewriter.Changed
}

/// The transformer that removes single-use bindings.
struct Struct<'a> {
	/// True when at least one binding was removed.
	Changed:bool,

	Options:&'a Options::Struct,
}

impl<'a> VisitMut for Struct<'a> {
	fn visit_block_mut(&mut self, Block:&mut syn::Block) {
		// Bottom-up: the inner blocks are processed before this one.
		visit_mut::visit_block_mut(self, Block);

		self.Eliminate(Block);
	}
}

impl<'a> Struct<'a> {
	/// Remove bindings from one block until none is eligible.
	fn Eliminate(&mut self, Block:&mut syn::Block) {
		loop {
			let Candidates = Eligible::Fn(Block, self.Options);

			let mut Removed = false;

			for Each in &Candidates {
				let Done = {
					Substitute(
						&mut Block.stmts[Each.Candidate.StmtIndex + 1..],
						&Each.Candidate.Identifier,
						&Each.Candidate.Initializer,
					)
				};

				match Done {
					true => {
						Block.stmts.remove(Each.Candidate.StmtIndex);

						self.Changed = true;

						Removed = true;

						break;
					},

					false => {},
				}
			}

			match Removed {
				true => {},

				false => break,
			}
		}
	}
}

/// Substitute the first read of `Target` in `Stmts` with `Replacement`.
fn Substitute(Stmts:&mut [Stmt], Target:&str, Replacement:&Expr) -> bool {
	let mut Visitor = Substitutor {
		Target,

		Replacement,

		Substituted:false,

		InOperandPosition:false,
	};

	for Statement in Stmts.iter_mut() {
		match Visitor.Substituted {
			true => break,

			false => {},
		}

		Visitor.visit_stmt_mut(Statement);
	}

	Visitor.Substituted
}

/// The visitor that replaces one identifier with one expression.
struct Substitutor<'a> {
	/// The identifier to replace.
	Target:&'a str,

	/// The expression that replaces it.
	Replacement:&'a Expr,

	/// True once the replacement has happened.
	Substituted:bool,

	/// True when the current position is an operand position (a binary or
	/// unary operand, a receiver, a field base, an index base, a callee, a
	/// `?` base, an await base, a cast base or a reference base), which
	/// decides whether the replacement is wrapped.
	InOperandPosition:bool,
}

impl<'a> VisitMut for Substitutor<'a> {
	fn visit_expr_mut(&mut self, Node:&mut Expr) {
		match self.Substituted {
			true => return,

			false => {},
		}

		match IsTargetIdentifier(Node, self.Target) {
			true => {
				*Node = match self.InOperandPosition
					&& Paren::Needs(self.Replacement)
				{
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
				let Saved = self.InOperandPosition;

				self.InOperandPosition = true;

				self.visit_expr_mut(&mut Binary.left);

				match self.Substituted {
					true => {},

					false => self.visit_expr_mut(&mut Binary.right),
				}

				self.InOperandPosition = Saved;
			},

			Expr::Unary(Unary) => {
				let Saved = self.InOperandPosition;

				self.InOperandPosition = true;

				self.visit_expr_mut(&mut Unary.expr);

				self.InOperandPosition = Saved;
			},

			Expr::Reference(Reference) => {
				let Saved = self.InOperandPosition;

				self.InOperandPosition = true;

				self.visit_expr_mut(&mut Reference.expr);

				self.InOperandPosition = Saved;
			},

			Expr::Try(Try) => {
				let Saved = self.InOperandPosition;

				self.InOperandPosition = true;

				self.visit_expr_mut(&mut Try.expr);

				self.InOperandPosition = Saved;
			},

			Expr::Await(Await) => {
				let Saved = self.InOperandPosition;

				self.InOperandPosition = true;

				self.visit_expr_mut(&mut Await.base);

				self.InOperandPosition = Saved;
			},

			Expr::Cast(Cast) => {
				let Saved = self.InOperandPosition;

				self.InOperandPosition = true;

				self.visit_expr_mut(&mut Cast.expr);

				self.InOperandPosition = Saved;
			},

			Expr::Field(Field) => {
				let Saved = self.InOperandPosition;

				self.InOperandPosition = true;

				self.visit_expr_mut(&mut Field.base);

				self.InOperandPosition = Saved;
			},

			Expr::Index(Index) => {
				let Saved = self.InOperandPosition;

				self.InOperandPosition = true;

				self.visit_expr_mut(&mut Index.expr);

				self.InOperandPosition = Saved;

				match self.Substituted {
					true => {},

					false => {
						self.InOperandPosition = false;

						self.visit_expr_mut(&mut Index.index);

						self.InOperandPosition = Saved;
					},
				}
			},

			Expr::Call(Call) => {
				let Saved = self.InOperandPosition;

				self.InOperandPosition = true;

				self.visit_expr_mut(&mut Call.func);

				self.InOperandPosition = Saved;

				match self.Substituted {
					true => {},

					false => {
						self.InOperandPosition = false;

						for Argument in &mut Call.args {
							self.visit_expr_mut(Argument);

							match self.Substituted {
								true => break,

								false => {},
							}
						}

						self.InOperandPosition = Saved;
					},
				}
			},

			Expr::MethodCall(Call) => {
				let Saved = self.InOperandPosition;

				self.InOperandPosition = true;

				self.visit_expr_mut(&mut Call.receiver);

				self.InOperandPosition = Saved;

				match self.Substituted {
					true => {},

					false => {
						self.InOperandPosition = false;

						for Argument in &mut Call.args {
							self.visit_expr_mut(Argument);

							match self.Substituted {
								true => break,

								false => {},
							}
						}

						self.InOperandPosition = Saved;
					},
				}
			},

			_ => {
				let Saved = self.InOperandPosition;

				self.InOperandPosition = false;

				visit_mut::visit_expr_mut(self, Node);

				self.InOperandPosition = Saved;
			},
		}
	}

	/// A shorthand field (`Type { X }`) renders as `X` alone while its
	/// colon is absent; replacing its value must add the colon so the
	/// replacement is not dropped when the struct is rendered.
	fn visit_field_value_mut(&mut self, Node:&mut syn::FieldValue) {
		match self.Substituted {
			true => return,

			false => {},
		}

		match Node.colon_token.is_none() {
			true => {
				let Matches = match &Node.member {
					syn::Member::Named(Identifier) => Identifier == self.Target,

					_ => false,
				};

				match Matches {
					true => {
						Node.colon_token = Some(Default::default());

						Node.expr = self.Replacement.clone();

						self.Substituted = true;

						return;
					},

					false => {},
				}
			},

			false => {},
		}

		visit_mut::visit_field_value_mut(self, Node);
	}

	/// Substitute inside a macro's token stream. The default visit does not
	/// descend into `Macro::tokens`.
	fn visit_expr_macro_mut(&mut self, Node:&mut syn::ExprMacro) {
		match self.Substituted {
			true => return,

			false => {},
		}

		match Safe_Macro(&Node.mac.path) && !Has_Top_Comma(self.Replacement) {
			false => return,

			true => {},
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

		match Safe_Macro(&Node.mac.path) && !Has_Top_Comma(self.Replacement) {
			false => return,

			true => {},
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
		match Count::Block_Shadows(&Block.stmts, self.Target) {
			true => {},

			false => visit_mut::visit_block_mut(self, Block),
		}
	}

	// Skip a closure whose parameter shadows the target.
	fn visit_expr_closure_mut(&mut self, Node:&mut syn::ExprClosure) {
		match Count::Closure_Shadows(Node, self.Target) {
			true => {},

			false => visit_mut::visit_expr_closure_mut(self, Node),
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
///
/// An identifier in an interpolation, field or path position (`#x`, `$x`,
/// `.x`, `::x`, `'x`, `@x`) is skipped: replacing it with an expression
/// would break the macro's own grammar (`quote!`, `macro_rules!`).
fn SubstituteInTokenStream(
	Tokens:TokenStream,

	Target:&str,

	Replacement:&TokenStream,
) -> (TokenStream, bool) {
	let Trees:Vec<TokenTree> = Tokens.into_iter().collect();

	let mut Result:Vec<TokenTree> = Vec::new();

	let mut Found = false;

	for (Index, Tree) in Trees.iter().enumerate() {
		match Found {
			true => {
				Result.push(Tree.clone());

				continue;
			},

			false => {},
		}

		match Tree {
			TokenTree::Ident(Identifier)
				if Identifier == Target && Safe_Ident(&Trees, Index) =>
			{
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

			Other => Result.push(Other.clone()),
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
