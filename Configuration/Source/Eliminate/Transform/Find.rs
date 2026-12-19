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

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::{
	Expr,
	Stmt,
	visit::{self, Visit},
};

use super::{Count, Live, Paren};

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

	/// True when the read is a `{X}` format capture inside a string literal:
	/// the span covers the whole literal and the replacement is the literal
	/// text with the capture renamed.
	pub Literal:bool,

	/// True when the read sits in a borrowing position (a method receiver, a
	/// field or index base, a reference base or a deref): an impure
	/// initialiser must not be spliced there, or its temporary dies before
	/// the borrow does.
	pub Borrow:bool,
}

/// The first read of `Target` in `Stmt`, with its replacement's wrap rule.
pub fn Fn(Stmt:&Stmt, Target:&str, Initializer:&Expr) -> Option<Struct> {
	let mut Finder = Struct_Finder {
		Target,

		Initializer,

		Found:None,

		InOperand:false,

		InBorrow:false,
	};

	Finder.visit_stmt(Stmt);

	Finder.Found
}

/// The visitor that locates one identifier occurrence.
struct Struct_Finder<'a> {
	Target:&'a str,

	Initializer:&'a Expr,

	Found:Option<Struct>,

	InOperand:bool,

	InBorrow:bool,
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
												&& Paren::Need(
													self.Initializer,
												),

											Shorthand:false,

											Literal:false,

											Borrow:self.InBorrow,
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

			Expr::Macro(Mac) => {
				match Is_Quote(&Mac.mac) {
					true => return,

					false => {},
				}

				match self.Search_Tokens(&Mac.mac.tokens) {
					true => return,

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

				let SavedBorrow = self.InBorrow;

				self.InOperand = true;

				self.InBorrow = matches!(Unary.op, syn::UnOp::Deref(_));

				self.visit_expr(&Unary.expr);

				self.InOperand = Saved;

				self.InBorrow = SavedBorrow;
			},

			Expr::Reference(Reference) => {
				let Saved = self.InOperand;

				let SavedBorrow = self.InBorrow;

				self.InOperand = true;

				self.InBorrow = true;

				self.visit_expr(&Reference.expr);

				self.InOperand = Saved;

				self.InBorrow = SavedBorrow;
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

				let SavedBorrow = self.InBorrow;

				self.InOperand = true;

				self.InBorrow = true;

				self.visit_expr(&Field.base);

				self.InOperand = Saved;

				self.InBorrow = SavedBorrow;
			},

			Expr::Index(Index) => {
				let Saved = self.InOperand;

				let SavedBorrow = self.InBorrow;

				self.InOperand = true;

				self.InBorrow = true;

				self.visit_expr(&Index.expr);

				self.InOperand = Saved;

				self.InBorrow = SavedBorrow;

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

						let SavedBorrow = self.InBorrow;

						self.InBorrow = false;

						for Argument in &Call.args {
							self.visit_expr(Argument);

							match self.Found {
								Some(_) => break,

								None => {},
							}
						}

						self.InOperand = Saved;

						self.InBorrow = SavedBorrow;
					},
				}
			},

			Expr::MethodCall(Call) => {
				let Saved = self.InOperand;

				let SavedBorrow = self.InBorrow;

				self.InOperand = true;

				self.InBorrow = true;

				self.visit_expr(&Call.receiver);

				self.InOperand = Saved;

				self.InBorrow = SavedBorrow;

				match self.Found {
					Some(_) => {},

					None => {
						self.InOperand = false;

						let SavedBorrow = self.InBorrow;

						self.InBorrow = false;

						for Argument in &Call.args {
							self.visit_expr(Argument);

							match self.Found {
								Some(_) => break,

								None => {},
							}
						}

						self.InOperand = Saved;

						self.InBorrow = SavedBorrow;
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

									Literal:false,

									Borrow:false,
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

	/// A macro statement (`format!(...)`, `dev_log!(...)`) reads the target
	/// through its token stream, which the AST visitor never walks.
	fn visit_stmt_macro(&mut self, Node:&'ast syn::StmtMacro) {
		match self.Found {
			Some(_) => return,

			None => {},
		}

		match Is_Quote(&Node.mac) {
			true => return,

			false => {},
		}

		self.Search_Tokens(&Node.mac.tokens);
	}
}

impl<'a> Struct_Finder<'a> {
	/// Locate the target inside a macro token stream: a plain identifier
	/// token is replaced by the initialiser, and a `{Name}` format capture
	/// inside a string literal is renamed to a plain path or literal.
	fn Search_Tokens(&mut self, Tokens:&TokenStream) -> bool {
		for Tree in Tokens.clone() {
			match Tree {
				TokenTree::Ident(Identifier) => {
					match Identifier == self.Target {
						true => {
							self.Found = Some(Struct {
								Span:Identifier.span(),

								Wrap:Paren::Need(self.Initializer),

								Shorthand:false,

								Literal:false,

								Borrow:false,
							});

							return true;
						},

						false => {},
					}
				},

				TokenTree::Group(Group) => {
					match self.Search_Tokens(&Group.stream()) {
						true => return true,

						false => {},
					}
				},

				TokenTree::Literal(Literal) => {
					match Live::Captures(&Literal.to_string(), self.Target) {
						true => {
							// A format capture accepts only a name or a
							// literal.
							match matches!(
								self.Initializer,
								Expr::Path(_) | Expr::Lit(_)
							) {
								true => {
									self.Found = Some(Struct {
										Span:Literal.span(),

										Wrap:false,

										Shorthand:false,

										Literal:true,

										Borrow:false,
									});

									return true;
								},

								false => {},
							}
						},

						false => {},
					}
				},

				_ => {},
			}
		}

		false
	}
}

/// Whether the macro is `quote!`/`quote_spanned!`: its token stream is
/// interpolation (`#name`), not ordinary expression positions, so a binding
/// must never be spliced into it.
pub fn Is_Quote(Mac:&syn::Macro) -> bool {
	match Mac.path.segments.last() {
		Some(Each) => {
			let Name = Each.ident.to_string();

			Name == "quote" || Name == "quote_spanned"
		},

		None => false,
	}
}
