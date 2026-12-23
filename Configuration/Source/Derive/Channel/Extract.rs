//! # Derive::Channel::Extract: a macro table read as data
//!
//! ## Contract
//!
//! - `Fn(Text, Path, Macro) -> Result<Vec<Event::Struct>, Vec<String>>`: parses
//!   the Rust source and returns the `Variant => "wire"` pairs of the first
//!   top-level `Macro` invocation, in source order.
//! - `Aliases(Text, Path) -> Result<Vec<(String, String)>, Vec<String>>`:
//!   returns every `("Rust", "TypeScript")` pair of the `const Aliases`
//!   declaration in the source, whether that declaration is a module item or a
//!   local item inside a test function.
//! - `Relay(Text, Path, Events) -> Result<Vec<Relay::Struct>, Vec<String>>`:
//!   reads every top-level array-of-arrays pair whose first element is a string
//!   literal or a `SkyEvent.<Variant>` member resolved through `Events`, and
//!   whose second is a call with a string-literal first argument.
//! - `Closure(Events, Calls) -> Vec<Route::Struct>`: joins each call's variant
//!   to the wire name the table states; a call whose variant the table omits
//!   yields no route.
//! - `Call(Text, Path) -> Result<Vec<Call::Struct>, Vec<String>>`: walks free
//!   functions and `impl` methods for `SkyEvent::Enum::<Variant>.AsStr()`
//!   calls.
//! - `MUST` keep the table in declaration order (mechanism: `Vec`).
//! - `RouteTable::Fn(Text, Path)`: reads the `Route::Alias`,
//!   `Route::Predicate`, `Route::Tier` and `Route::Swallow` constants of the
//!   same Rust module as typed rows.
//! - Refuses a source that does not parse, a table body that does not parse and
//!   a missing invocation with `Err(Vec<String>)` prefixed with `Path`
//!   (mechanism: `Result` and `syn`).
//!
//! ## Limits
//!
//! - Does not expand the macro; it parses the invocation tokens.
//! - Reads only the first top-level item whose macro path is `Macro`.
//! - `Aliases` reads only a `const Aliases` whose initializer is a literal
//!   array of string pairs; a computed alias table yields no rows.
//! - `Relay` reads only top-level variable declarations whose initialiser is an
//!   array; it does not verify that the call's argument is a DOM event, and it
//!   leaves out a pair whose channel is neither a string literal nor a known
//!   `SkyEvent` variant.
//! - `Call` descends only into `syn::Item::Fn` and `syn::Item::Impl` methods,
//!   not into closures or nested functions.
//!
//! Cohesive mechanism: `Fn`, `Relay`, `Closure` and `Call` are the stages of
//! one channel derivation; the private `Table`, `AliasPairs`, `RelayExtractor`,
//! `Collect`, `Channel`, `Walk`, `Visit` and `Variant` helpers serve only the
//! stage beside them.

use syn::parse::{Parse, ParseStream};

use super::Project::{Call, Event, Relay, Route};

pub mod RouteTable;

/// Read the first event table the `Macro` invocation states.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, the invocation body is not a
/// `Variant => "wire"` table, or no top-level invocation of `Macro` exists.
pub fn Fn(
	Text:&str,

	Path:&str,

	Macro:&str,
) -> Result<Vec<Event::Struct>, Vec<String>> {
	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	for Each in &Source.items {
		match Each {
			syn::Item::Macro(Value) => {
				match Value.mac.path.is_ident(Macro) {
					true => {
						return Ok(M!(Take_Ok(
							Value.mac.parse_body::<Table>(),
							Each,
							Each,
							{
								return Err(vec![format!("{Path}: {Each}")]);
							}
						))
						.Pair
						.into_iter()
						.map(|(Variant, Wire)| Event::Struct { Variant, Wire })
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

			Pair.push((
				Variant.to_string(),
				{
					let Eliminated:syn::LitStr = Input.parse()?;

					Eliminated
				}
				.value(),
			));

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

/// Read the `const Aliases` pair table declared in one Rust module.
///
/// A `const Aliases:&[(&str, &str)] = &[("Rust", "TypeScript"), ...]` may be a
/// module item (as in `Channel.rs`'s test module) or a local item inside a
/// function (as in `SkyEvent.rs`'s parity test); both are read.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse or no `Aliases` table exists.
pub fn Aliases(
	Text:&str,

	Path:&str,
) -> Result<Vec<(String, String)>, Vec<String>> {
	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	struct Collector {
		/// The pairs of the last `Aliases` declaration seen.
		Found:Vec<(String, String)>,
	}

	impl<'ast> syn::visit::Visit<'ast> for Collector {
		/// Read one `const Aliases` initializer when it is a pair table.
		fn visit_item_const(&mut self, Node:&'ast syn::ItemConst) {
			if Node.ident == "Aliases" {
				if let Some(Pairs) = AliasPairs(&Node.expr) {
					self.Found = Pairs;
				}
			}

			syn::visit::visit_item_const(self, Node);
		}
	}

	let mut Collector = Collector { Found:Vec::new() };

	syn::visit::Visit::visit_file(&mut Collector, &Source);

	if Collector.Found.is_empty() {
		return Err(vec![format!("{Path}: no `Aliases` table")]);
	}

	Ok(Collector.Found)
}

/// The string pairs of a `&[("Rust", "TypeScript"), ...]` initializer.
fn AliasPairs(Expression:&syn::Expr) -> Option<Vec<(String, String)>> {
	match Expression {
		syn::Expr::Reference(Value) => AliasPairs(&Value.expr),

		syn::Expr::Array(Value) => {
			let mut Pairs:Vec<(String, String)> = Vec::new();

			for Each in &Value.elems {
				let syn::Expr::Tuple(Tuple) = Each else {
					return None;
				};

				if Tuple.elems.len() != 2 {
					return None;
				}

				let mut Elements = Tuple.elems.iter();

				let Rust = crate::Derive::Table::Str::Fn(Elements.next()?)?;

				let TypeScript =
					crate::Derive::Table::Str::Fn(Elements.next()?)?;

				Pairs.push((Rust, TypeScript));
			}

			Some(Pairs)
		},

		_ => None,
	}
}

/// Read every relay pair in a TypeScript module.
///
/// A relay is a top-level two-element array: a channel (either a string
/// literal or a `SkyEvent.<Variant>` member resolved through `Events`) and a
/// call whose first argument is a string literal. Only that shape is read;
/// anything else is left out rather than guessed.
///
/// # Errors
///
/// Returns `Err` when the module fails to parse, as reported by
/// `Editor::Parse::Fn`.
pub fn Relay(
	Text:&str,

	Path:&str,

	Events:&[Event::Struct],
) -> Result<Vec<Relay::Struct>, Vec<String>> {
	use crate::Derive::Editor::Parse;

	Parse::Fn(Text, Path, RelayExtractor { Events })
}

/// The relay selection pass.
struct RelayExtractor<'a> {
	/// The event table that turns a variant name into its wire string.
	Events:&'a [Event::Struct],
}

impl crate::Derive::Editor::Parse::Visit<Vec<Relay::Struct>>
	for RelayExtractor<'_>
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
							) => {
								Collect(
									&Array.elements,
									self.Events,
									&mut Pairs,
								)
							},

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

	Events:&[Event::Struct],

	Pairs:&mut Vec<Relay::Struct>,
) {
	for Each in Elements {
		let Inner = match Each {
			oxc_ast::ast::ArrayExpressionElement::ArrayExpression(Value) => {
				Value
			},

			_ => continue,
		};

		Pairs.push(Relay::Struct { Source: match Inner.elements.first() {
			Some(oxc_ast::ast::ArrayExpressionElement::StringLiteral(
				Value,
			)) => {
				match Value.value.as_str() {
					Some(Each) => Each.to_string(),

					None => continue,
				}
			},

			Some(
				oxc_ast::ast::ArrayExpressionElement::StaticMemberExpression(
					Value,
				),
			) => {
				let Variant = match &Value.object {
					oxc_ast::ast::Expression::Identifier(Object)

						if Object.name.as_str() == "SkyEvent" =>
					{
						Value.property.name.as_str()
					},

					_ => continue,
				};

				match Events.iter().find(|Each| Each.Variant == Variant) {
					Some(Each) => Each.Wire.clone(),

					None => continue,
				}
			},

			_ => continue,
		}, Target: match Inner.elements.get(1) {
			Some(oxc_ast::ast::ArrayExpressionElement::CallExpression(
				Value,
			)) => {
				match Value.arguments.first().and_then(Channel) {
					Some(Each) => Each.to_string(),

					None => continue,
				}
			},

			_ => continue,
		} });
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
			Function:Each.Function.clone(),

			Variant:Each.Variant.clone(),

			Wire,
		});
	}

	Routes
}

/// Read every `SkyEvent::Enum::<Variant>.AsStr()` call site.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse.
pub fn Call(Text:&str, Path:&str) -> Result<Vec<Call::Struct>, Vec<String>> {
	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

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
								Function:Function.to_string(),

								Variant:Name,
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
