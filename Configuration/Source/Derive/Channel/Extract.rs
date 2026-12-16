//! # Derive::Channel::Extract: a macro table read as data
//!
//! ## What this is
//!
//! Finds the event-table macro invocation and parses its
//! `Variant => "wire",` repetition into owned records.
//!
//! ## Why it exists
//!
//! The table is not a `match` or an enum with discriminants - it is a macro
//! invocation whose body becomes both. A parser that reads the invocation's
//! tokens sees exactly what the expansion will contain, without expanding it.
//!
//! ## What it refuses
//!
//! - An expanded guess: the invocation is parsed, not the macro definition.
//! - A partial table: a body that does not parse is an error with the position,
//!   never a shorter list.
//!
//! Implementation detail: `Table` is the invocation's grammar and is used by
//! `Fn` alone.

use FactoryMacro::T;
use syn::parse::{Parse, ParseStream};

use super::Project::{Call, Event, Relay, Route};

/// Read one event table.
pub fn Fn(
	Text:&str,

	Path:&str,

	Macro:&str,
) -> Result<Vec<Event::Struct>, Vec<String>> {
	let Source = match syn::parse_file(Text) {
		Ok(Each) => Each,

		Err(Each) => {
			return Err(vec![format!("{Path}: {Each}")]);
		},
	};

	for Each in &Source.items {
		match Each {
			syn::Item::Macro(Value) => {
				match Value.mac.path.is_ident(Macro) {
					true => {
						let Table = match Value.mac.parse_body::<Table>() {
							Ok(Each) => Each,

							Err(Each) => {
								return Err(vec![format!("{Path}: {Each}")]);
							},
						};

						return Ok(Table
							.Pair
							.into_iter()
							.map(|(Variant, Wire)| {
								Event::Struct { Variant, Wire }
							})
							.collect());
					},

					false => {},
				}
			},

			_ => {},
		}
	}

	Err(vec![format!("{Path}: no `{Macro}` invocation")])
}

/// The invocation's grammar: `Variant => "wire",` repeated.
struct Table {
	/// The pairs, in source order.
	Pair:Vec<(String, String)>,
}

impl Parse for Table {
	fn parse(Input:ParseStream<'_>) -> syn::Result<Self> {
		let mut Pair:Vec<(String, String)> = Vec::new();

		while !Input.is_empty() {
			let Variant:syn::Ident = Input.parse()?;

			Input.parse::<syn::Token![=>]>()?;

			let Wire:syn::LitStr = Input.parse()?;

			Pair.push((Variant.to_string(), Wire.value()));

			match Input.peek(syn::Token![,]) {
				true => {
					Input.parse::<syn::Token![,]>()?;
				},

				false => {},
			}
		}

		Ok(Table { Pair })
	}
}

/// Read every relay pair in a TypeScript module.
///
/// A relay is a two-element array: a channel string and a call whose first
/// argument is the DOM event. Only that shape is read; anything else is left
/// out rather than guessed.
pub fn Relay(Text:&str, Path:&str) -> Result<Vec<Relay::Struct>, Vec<String>> {
	use crate::Derive::Editor::Parse;

	Parse::Fn(Text, Path, RelayExtractor)
}

/// The relay selection pass.
struct RelayExtractor;

impl crate::Derive::Editor::Parse::Visit<Vec<Relay::Struct>>
	for RelayExtractor
{
	fn Fn(
		&self,

		Program:&oxc_ast::ast::Program<'_>,
	) -> Result<Vec<Relay::Struct>, Vec<String>> {
		let mut Pairs:Vec<Relay::Struct> = Vec::new();

		for Each in &Program.body {
			match Each {
				oxc_ast::ast::Statement::VariableDeclaration(Value) => {
					for Declarator in &Value.declarations {
						match &Declarator.init {
							Some(
								oxc_ast::ast::Expression::ArrayExpression(
									Array,
								),
							) => Collect(&Array.elements, &mut Pairs),

							_ => {},
						}
					}
				},

				_ => {},
			}
		}

		Ok(Pairs)
	}
}

/// Collect the relay pairs from one array of arrays.
fn Collect<'a>(
	Elements:&'a [oxc_ast::ast::ArrayExpressionElement<'a>],

	Pairs:&mut Vec<Relay::Struct>,
) {
	for Each in Elements {
		let Inner = match Each {
			oxc_ast::ast::ArrayExpressionElement::ArrayExpression(Value) => {
				Value
			},

			_ => continue,
		};

		let Source = match Inner.elements.first() {
			Some(oxc_ast::ast::ArrayExpressionElement::StringLiteral(
				Value,
			)) => {
				T!(Value.value.as_str() |> Map(|Each| Each.to_string()) |> Default)
			},

			_ => continue,
		};

		let Target = match Inner.elements.get(1) {
			Some(oxc_ast::ast::ArrayExpressionElement::CallExpression(
				Value,
			)) => {
				match Value.arguments.first().and_then(Channel) {
					Some(Each) => Each.to_string(),

					None => continue,
				}
			},

			_ => continue,
		};

		Pairs.push(Relay::Struct { Source, Target });
	}
}

/// The string literal an argument is, when it is one.
fn Channel<'a>(Argument:&'a oxc_ast::ast::Argument<'a>) -> Option<&'a str> {
	match Argument {
		oxc_ast::ast::Argument::StringLiteral(Value) => Value.value.as_str(),

		_ => None,
	}
}

/// Join emitted variants to the wire names the table states.
///
/// A call whose variant the table does not state yields no route: the join is
/// the fact, and half a fact is not one.
pub fn Closure(
	Events:&[Event::Struct],

	Calls:&[Call::Struct],
) -> Vec<Route::Struct> {
	let mut Routes:Vec<Route::Struct> = Vec::new();

	for Each in Calls {
		let Wire =
			match Events.iter().find(|Value| Value.Variant == Each.Variant) {
				Some(Value) => Value.Wire.clone(),

				None => continue,
			};

		Routes.push(Route::Struct {
			Variant:Each.Variant.clone(),

			Wire,

			Function:Each.Function.clone(),
		});
	}

	Routes
}

/// Read every `SkyEvent::Enum::<Variant>.AsStr()` call site.
pub fn Call(Text:&str, Path:&str) -> Result<Vec<Call::Struct>, Vec<String>> {
	let Source = match syn::parse_file(Text) {
		Ok(Each) => Each,

		Err(Each) => {
			return Err(vec![format!("{Path}: {Each}")]);
		},
	};

	let mut Calls:Vec<Call::Struct> = Vec::new();

	for Each in &Source.items {
		match Each {
			syn::Item::Fn(Value) => {
				Walk(&Value.block, &Value.sig.ident.to_string(), &mut Calls);
			},

			// Most emitters are methods, not free functions: an `impl` block is
			// where a provider's call sites actually live.
			syn::Item::Impl(Value) => {
				for Member in &Value.items {
					match Member {
						syn::ImplItem::Fn(Function) => {
							Walk(
								&Function.block,
								&Function.sig.ident.to_string(),
								&mut Calls,
							);
						},

						_ => {},
					}
				}
			},

			_ => {},
		}
	}

	Ok(Calls)
}

/// Walk one block for variant uses.
fn Walk(Block:&syn::Block, Function:&str, Calls:&mut Vec<Call::Struct>) {
	for Each in &Block.stmts {
		match Each {
			syn::Stmt::Local(Value) => {
				match &Value.init {
					Some(Value) => Visit(&Value.expr, Function, Calls),

					None => {},
				}
			},

			syn::Stmt::Expr(Value, _) => Visit(Value, Function, Calls),

			_ => {},
		}
	}
}

/// Walk one expression for variant uses.
fn Visit(Expression:&syn::Expr, Function:&str, Calls:&mut Vec<Call::Struct>) {
	match Expression {
		syn::Expr::MethodCall(Value) => {
			match Value.method.to_string().as_str() {
				"AsStr" => {
					match Variant(&Value.receiver) {
						Some(Name) => {
							Calls.push(Call::Struct {
								Variant:Name,

								Function:Function.to_string(),
							})
						},

						None => {},
					}
				},

				_ => {},
			}

			Visit(&Value.receiver, Function, Calls);

			for Arg in &Value.args {
				Visit(Arg, Function, Calls);
			}
		},

		syn::Expr::Call(Value) => {
			Visit(&Value.func, Function, Calls);

			for Arg in &Value.args {
				Visit(Arg, Function, Calls);
			}
		},

		syn::Expr::Block(Value) => Walk(&Value.block, Function, Calls),

		// `.await`, `?`, casts and control flow all wrap the expression that
		// carries the call; without these arms the walk stops at the wrapper.
		syn::Expr::Await(Value) => Visit(&Value.base, Function, Calls),

		syn::Expr::Try(Value) => Visit(&Value.expr, Function, Calls),

		syn::Expr::Cast(Value) => Visit(&Value.expr, Function, Calls),

		syn::Expr::Assign(Value) => {
			Visit(&Value.left, Function, Calls);

			Visit(&Value.right, Function, Calls);
		},

		syn::Expr::If(Value) => {
			Visit(&Value.cond, Function, Calls);

			Walk(&Value.then_branch, Function, Calls);

			match &Value.else_branch {
				Some((_, Each)) => Visit(Each, Function, Calls),

				None => {},
			}
		},

		syn::Expr::Match(Value) => {
			Visit(&Value.expr, Function, Calls);

			for Arm in &Value.arms {
				Visit(&Arm.body, Function, Calls);
			}
		},

		syn::Expr::Paren(Value) => Visit(&Value.expr, Function, Calls),

		syn::Expr::Reference(Value) => Visit(&Value.expr, Function, Calls),

		syn::Expr::Unary(Value) => Visit(&Value.expr, Function, Calls),

		_ => {},
	}
}

/// The variant a `SkyEvent::Enum::<Variant>` path names.
fn Variant(Expression:&syn::Expr) -> Option<String> {
	match Expression {
		syn::Expr::Path(Value) => {
			let Segments:Vec<String> = Value
				.path
				.segments
				.iter()
				.map(|Each| Each.ident.to_string())
				.collect();

			match Segments.len() >= 3 && Segments[Segments.len() - 2] == "Enum"
			{
				true => Some(Segments[Segments.len() - 1].clone()),

				false => None,
			}
		},

		_ => None,
	}
}
