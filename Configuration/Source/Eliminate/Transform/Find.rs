//! # Eliminate::Transform::Find: where the one read sits in a statement
//!
//! ## What this is
//!
//! The `Visit` twin of the rewriter's substitution visitor: it walks a
//! statement until it meets the one read of the target identifier and returns
//! that token's span and whether the initialiser needs parentheses there.
//!
//! ## Why it exists
//!
//! The byte-preserving path edits text, so it needs the byte range of the
//! identifier it replaces rather than a canonical rendering of the whole
//! statement. Walking the same shapes the rewriter walks - plain paths,
//! macro token streams, shadowing blocks and closure parameters - keeps the
//! two paths in agreement.
//!
//! ## What it refuses
//!
//! - A second read: the visitor stops at the first match.
//! - A macro miss: an identifier token inside a macro stream is located by its
//!   own span.
//! - A shadowed read: an inner block or closure that re-declares the name is
//!   skipped.

use proc_macro2::{Group, Span, TokenStream, TokenTree};
use quote::ToTokens;
use syn::{
	Expr,
	Stmt,
	visit::{self, Visit},
};

use super::{Count, Paren};

/// Where the one read sits, and whether its replacement must be wrapped.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The span of the identifier token that is the read.
	pub Span:Span,

	/// True when the read sits in an operand position (a binary or unary
	/// operand, a receiver, a field base, an index base, a callee, a `?`
	/// base, an await base, a cast base or a reference base) and the
	/// initialiser must be parenthesised.
	pub Wrap:bool,

	/// True when the read is a shorthand struct field (`Type { X }`), whose
	/// replacement must be written `X: <init>` instead of a bare expression.
	pub Shorthand:bool,
}

/// The first read of `Target` in `Stmt`, with its replacement's wrap rule.
pub fn Fn(Stmt:&Stmt, Target:&str, Initializer:&Expr) -> Option<Struct> {
	let mut Finder =
		Struct_Finder { Target, Initializer, Found:None, InOperand:false };

	Finder.visit_stmt(Stmt);

	Finder.Found
}

/// The visitor that locates one identifier occurrence.
struct Struct_Finder<'a> {
	Target:&'a str,

	Initializer:&'a Expr,

	Found:Option<Struct>,

	InOperand:bool,
}

impl<'a, 'ast> Visit<'ast> for Struct_Finder<'a> {
	fn visit_expr(&mut self, Node:&'ast Expr) {
		match self.Found {
			Some(_) => return,

			None => {},
		}

		match Node {
			Expr::Path(Path) => {
				match Path.qself.is_none() {
					true => {
						match Path.path.get_ident() {
							Some(Identifier) => {
								match Identifier == self.Target {
									true => {
										self.Found = Some(Struct {
											Span:Identifier.span(),

											Wrap:self.InOperand
												&& Paren::Needs(
													self.Initializer,
												),

											Shorthand:false,
										});

										return;
									},

									false => {},
								}
							},

							None => {},
						}
					},

					false => {},
				}
			},

			_ => {},
		}

		match Node {
			Expr::Binary(Binary) => {
				let Saved = self.InOperand;

				self.InOperand = true;

				self.visit_expr(&Binary.left);

				match self.Found {
					Some(_) => {},

					None => self.visit_expr(&Binary.right),
				}

				self.InOperand = Saved;
			},

			Expr::Unary(Unary) => {
				let Saved = self.InOperand;

				self.InOperand = true;

				self.visit_expr(&Unary.expr);

				self.InOperand = Saved;
			},

			Expr::Reference(Reference) => {
				let Saved = self.InOperand;

				self.InOperand = true;

				self.visit_expr(&Reference.expr);

				self.InOperand = Saved;
			},

			Expr::Try(Try) => {
				let Saved = self.InOperand;

				self.InOperand = true;

				self.visit_expr(&Try.expr);

				self.InOperand = Saved;
			},

			Expr::Await(Await) => {
				let Saved = self.InOperand;

				self.InOperand = true;

				self.visit_expr(&Await.base);

				self.InOperand = Saved;
			},

			Expr::Cast(Cast) => {
				let Saved = self.InOperand;

				self.InOperand = true;

				self.visit_expr(&Cast.expr);

				self.InOperand = Saved;
			},

			Expr::Field(Field) => {
				let Saved = self.InOperand;

				self.InOperand = true;

				self.visit_expr(&Field.base);

				self.InOperand = Saved;
			},

			Expr::Index(Index) => {
				let Saved = self.InOperand;

				self.InOperand = true;

				self.visit_expr(&Index.expr);

				self.InOperand = Saved;

				match self.Found {
					Some(_) => {},

					None => {
						self.InOperand = false;

						self.visit_expr(&Index.index);

						self.InOperand = Saved;
					},
				}
			},

			Expr::Call(Call) => {
				let Saved = self.InOperand;

				self.InOperand = true;

				self.visit_expr(&Call.func);

				self.InOperand = Saved;

				match self.Found {
					Some(_) => {},

					None => {
						self.InOperand = false;

						for Argument in &Call.args {
							self.visit_expr(Argument);

							match self.Found {
								Some(_) => break,

								None => {},
							}
						}

						self.InOperand = Saved;
					},
				}
			},

			Expr::MethodCall(Call) => {
				let Saved = self.InOperand;

				self.InOperand = true;

				self.visit_expr(&Call.receiver);

				self.InOperand = Saved;

				match self.Found {
					Some(_) => {},

					None => {
						self.InOperand = false;

						for Argument in &Call.args {
							self.visit_expr(Argument);

							match self.Found {
								Some(_) => break,

								None => {},
							}
						}

						self.InOperand = Saved;
					},
				}
			},

			_ => {
				let Saved = self.InOperand;

				self.InOperand = false;

				visit::visit_expr(self, Node);

				self.InOperand = Saved;
			},
		}
	}

	/// A shorthand field (`Type { X }`) reads `X` as its value; the byte
	/// edit must add the colon so the replacement stays a field value.
	fn visit_field_value(&mut self, Node:&'ast syn::FieldValue) {
		match self.Found {
			Some(_) => return,

			None => {},
		}

		match Node.colon_token.is_none() {
			true => {
				match &Node.member {
					syn::Member::Named(Identifier) => {
						match Identifier == self.Target {
							true => {
								self.Found = Some(Struct {
									Span:Identifier.span(),

									Wrap:false,

									Shorthand:true,
								});

								return;
							},

							false => {},
						}
					},

					_ => {},
				}
			},

			false => {},
		}

		visit::visit_field_value(self, Node);
	}

	fn visit_expr_macro(&mut self, Node:&'ast syn::ExprMacro) {
		match self.Found {
			Some(_) => return,

			None => {},
		}

		match Safe_Macro(&Node.mac.path) && !Has_Top_Comma(&self.Initializer) {
			false => return,

			true => {},
		}

		match FindInTokenStream(&Node.mac.tokens, self.Target) {
			Some(Found) => {
				self.Found =
					Some(Struct { Span:Found, Wrap:false, Shorthand:false })
			},

			None => {},
		}
	}

	fn visit_stmt_macro(&mut self, Node:&'ast syn::StmtMacro) {
		match self.Found {
			Some(_) => return,

			None => {},
		}

		match Safe_Macro(&Node.mac.path) && !Has_Top_Comma(&self.Initializer) {
			false => return,

			true => {},
		}

		match FindInTokenStream(&Node.mac.tokens, self.Target) {
			Some(Found) => {
				self.Found =
					Some(Struct { Span:Found, Wrap:false, Shorthand:false })
			},

			None => {},
		}
	}

	fn visit_block(&mut self, Block:&'ast syn::Block) {
		match Count::Block_Shadows(&Block.stmts, self.Target) {
			true => {},

			false => visit::visit_block(self, Block),
		}
	}

	fn visit_expr_closure(&mut self, Node:&'ast syn::ExprClosure) {
		match Count::Closure_Shadows(Node, self.Target) {
			true => {},

			false => visit::visit_expr_closure(self, Node),
		}
	}
}

/// The span of the first matching identifier token, descending into groups.
///
/// An identifier in an interpolation, field or path position (`#x`, `$x`,
/// `.x`, `::x`, `'x`, `@x`) is skipped: replacing it with an expression
/// would break the macro's own grammar (`quote!`, `macro_rules!`).
fn FindInTokenStream(Tokens:&TokenStream, Target:&str) -> Option<Span> {
	let Trees:Vec<TokenTree> = Tokens.clone().into_iter().collect();

	for (Index, Tree) in Trees.iter().enumerate() {
		match Tree {
			TokenTree::Ident(Identifier)
				if Identifier == Target && Safe_Ident(&Trees, Index) =>
			{
				return Some(Identifier.span());
			},

			TokenTree::Group(Group) => {
				match FindInTokenStream(&Group.stream(), Target) {
					Some(Found) => return Some(Found),

					None => {},
				}
			},

			_ => {},
		}
	}

	None
}

/// Whether an identifier token may be replaced by an arbitrary expression.
pub(super) fn Safe_Ident(Trees:&[TokenTree], Index:usize) -> bool {
	match Index {
		0 => true,

		_ => {
			match &Trees[Index - 1] {
				TokenTree::Punct(Each) => {
					match Each.as_char() {
						'#' | '$' | '.' | '\'' | '@' => false,

						':' => {
							// `::` path segment only; a single colon (a json!
							// or struct field) is an ordinary argument
							// position.
							match Each.spacing() {
								proc_macro2::Spacing::Joint => false,

								proc_macro2::Spacing::Alone => {
									match Trees.get(Index - 2) {
										Some(TokenTree::Punct(Prev)) => {
											Prev.as_char() != ':'
										},

										_ => true,
									}
								},
							}
						},

						_ => true,
					}
				},

				_ => true,
			}
		},
	}
}

/// Whether the initialiser has a top-level comma: a closure with several
/// parameters or an unparenthesised tuple, which a shape call would split
/// into several arguments.
pub(super) fn Has_Top_Comma(E:&Expr) -> bool {
	let mut Tokens = TokenStream::new();

	E.to_tokens(&mut Tokens);

	Tokens.into_iter().any(|Tree| {
		match Tree {
			TokenTree::Punct(Punct) => Punct.as_char() == ',',

			_ => false,
		}
	})
}

/// Whether a macro's token stream may receive a substituted expression.
///
/// `macro_rules!` defines its own `$` metavariables, `stringify!` and
/// `concat_idents!` depend on the spelling of the identifier itself.
pub(super) fn Safe_Macro(Path:&syn::Path) -> bool {
	match Path.segments.last() {
		Some(Last) => {
			!matches!(
				Last.ident.to_string().as_str(),
				"macro_rules" | "stringify" | "concat_idents"
			)
		},

		None => true,
	}
}
