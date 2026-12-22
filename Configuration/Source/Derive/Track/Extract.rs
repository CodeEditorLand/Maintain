//! # Derive::Track::Extract: the dispatcher and its domains, read structurally
//!
//! ## Contract
//!
//! - `Fn(Root:&Path) -> Result<Vec<Domain::Struct>, Vec<String>>`: read the
//!   dispatcher at `Root` with `.rs` appended for the ordered
//!   `Try!`/`TryDeclining!` sequence, descending into the generated
//!   `EffectClaims::Domain` branch so a conditionally reached domain keeps its
//!   place, then each `<Root>/<Name>.rs` for the predicate its `Matches` states
//!   and the operations its `CreateEffect` implements, returning one
//!   `Domain::Struct` per domain in dispatcher order.
//! - `Compare(Domains:&[Domain::Struct]) -> Vec<Selection::Struct>`: for each
//!   domain, compare the exact methods its predicate claims with the operations
//!   its handler implements and report `Unimplemented` and `Unclaimed`.
//! - `MUST` assign `Order` from the domain's position in the dispatcher
//!   sequence (mechanism: enumeration index in `Fn`).
//! - `MUST` read only the outer `match` on `MethodName` (mechanism: `Find`).
//! - Refuses a missing dispatcher `Fn`, a missing `Try!` sequence, a missing
//!   `Matches` or `CreateEffect`, an unreadable or unparseable file, and a pool
//!   error (mechanism: `Result<_, Vec<String>>`).
//!
//! ## Limits
//!
//! - Reads top-level function declarations only; a nested match inside a
//!   handler cannot become an external operation.
//! - A `Matches` body with no `match` is classified from its last expression
//!   only; an unclassified form becomes `Other`, never a prefix.
//! - Does not repair a discrepancy; `Compare` reports it.
//! - `Root` is the dispatcher path without its `.rs` extension; the child
//!   modules are read beside it as `<Root>/<Name>.rs`.
//!
//! Because: the dispatcher's behaviour is the interaction of three lists, and
//! parsing them gives the implemented set, the claimed set and the precedence
//! exactly.
//!
//! Implementation detail: `Module`, `Accepts`, `Read`, `Order`, `Collect`,
//! `Collect_Else`, `Function`, `Find`, `Forms`, `ExprForms`, `Arms`,
//! `Patterns`, `IsMethod`, `Literal` and `Text` are used by `Fn` and `Compare`
//! alone.

use std::path::Path;

use syn::{Expr, File, Item, Lit, Pat, Stmt};

use super::Project::{Domain, Predicate, Selection};

/// Read one Track dispatcher and its domain modules.
///
/// # Errors
///
/// Returns `Err(Vec<String>)` naming what was missing or unparseable when the
/// dispatcher or a domain file cannot be read or parsed, when the dispatcher
/// lacks `Fn` or a `Try!` sequence, when a domain lacks `Matches` or
/// `CreateEffect`, or when the pool reports an error.
pub fn Fn(Root:&Path) -> Result<Vec<Domain::Struct>, Vec<String>> {
	let Dispatcher = Root.with_extension("rs");

	let Source = Read(&Dispatcher)?;

	let Order = Order(&Source)?;

	// Every domain is its own file, read and parsed on its own, so the modules
	// are read on the pool; the plan's order is restored below from the index
	// the answer is built from, because the pool keeps the input's order.
	let Base = Root.to_path_buf();

	let Done = match crate::Runtime::Pool::Fn(
		&Order,
		|Name:&String| -> crate::Runtime::Error::Result::Type<
			Result<Domain::Struct, Vec<String>>,
		> { Ok(Module(&Base, Name)) },
	) {
		Ok(Done) => Done,

		// A pool error, if the work reports one, is carried across as a single
		// message line.
		Err(Cause) => return Err(vec![Cause.to_string()]),
	};

	let mut Domains:Vec<Domain::Struct> = Vec::with_capacity(Done.len());

	for (Index, Each) in Done.into_iter().enumerate() {
		let mut Domain = Each?;

		Domain.Order = Index as u32;

		Domains.push(Domain);
	}

	Ok(Domains)
}

/// Read one domain module and the two functions a domain must carry.
fn Module(Base:&Path, Name:&str) -> Result<Domain::Struct, Vec<String>> {
	let Module = Read(&Base.join(format!("{Name}.rs")))?;

	let Predicate = match Function(&Module, "Matches") {
		Some(Each) => Forms(Each.block.stmts.as_slice()),

		None => {
			return Err(vec![format!("`{Name}` has no `Matches` function")]);
		},
	};

	let Operation = match Function(&Module, "CreateEffect") {
		Some(Each) => Arms(Each.block.stmts.as_slice()),

		None => {
			return Err(vec![format!(
				"`{Name}` has no `CreateEffect` function"
			)]);
		},
	};

	Ok(Domain::Struct {
		Name:Name.to_string(),

		// Replaced by the caller with the module's position in the plan.
		Operation,

		Order:0,

		Predicate,
	})
}

/// The disagreement between what each domain claims and what it implements.
pub fn Compare(Domains:&[Domain::Struct]) -> Vec<Selection::Struct> {
	let mut Selections:Vec<Selection::Struct> = Vec::new();

	for Domain in Domains {
		let Claimed:Vec<String> = Domain
			.Predicate
			.iter()
			.filter_map(|Each| {
				match Each {
					Predicate::Enum::Exact(Text) => Some(Text.clone()),

					_ => None,
				}
			})
			.collect();

		let Implemented = Domain.Operation.clone();

		let Unimplemented:Vec<String> = Claimed
			.iter()
			.filter(|Text| !Implemented.iter().any(|Value| Value == *Text))
			.cloned()
			.collect();

		let Unclaimed:Vec<String> = Implemented
			.iter()
			.filter(|Text| {
				!Domain.Predicate.iter().any(|Form| Accepts(Form, Text))
			})
			.cloned()
			.collect();

		Selections.push(Selection::Struct {
			Claimed,

			Domain:Domain.Name.clone(),

			Implemented,

			Unclaimed,

			Unimplemented,
		});
	}

	Selections
}

/// Whether one predicate form accepts a method name.
fn Accepts(Form:&Predicate::Enum, Method:&str) -> bool {
	match Form {
		Predicate::Enum::Exact(Text) => Text == Method,

		Predicate::Enum::Prefix(Text) => Method.starts_with(Text.as_str()),

		Predicate::Enum::Suffix(Text) => Method.ends_with(Text.as_str()),

		Predicate::Enum::Other(_) => false,
	}
}

/// Read and parse one Rust file.
fn Read(Path:&Path) -> Result<File, Vec<String>> {
	Hosted::Code::Parse::Fn(Path)
}

/// The `Try!`/`TryDeclining!` sequence, in source order, including a domain
/// reached inside the generated `if` branch.
fn Order(Source:&File) -> Result<Vec<String>, Vec<String>> {
	let Function = M!(Take_Some_Or(Function(Source, "Fn"), Each, {
		return Err(vec!["the dispatcher has no `Fn` function".to_string()]);
	}));

	let mut Names:Vec<String> = Vec::new();

	Collect(&Function.block.stmts, &mut Names)?;

	match Names.is_empty() {
		true => Err(vec!["the dispatcher has no `Try!` sequence".to_string()]),

		false => Ok(Names),
	}
}

/// Collect the `Try!`/`TryDeclining!` names in one statement list, descending
/// into the generated `if` branch that selects a domain through
/// `EffectClaims::Domain`.
fn Collect(
	Statements:&[Stmt],

	Names:&mut Vec<String>,
) -> Result<(), Vec<String>> {
	for Each in Statements {
		match Each {
			Stmt::Macro(Value) => {
				match Value.mac.path.is_ident("Try")
					|| Value.mac.path.is_ident("TryDeclining")
				{
					true => {
						match Value.mac.parse_body::<syn::Ident>() {
							Ok(Ident) => Names.push(Ident.to_string()),

							Err(Each) => {
								return Err(vec![format!(
									"`Try!` body: {Each}"
								)]);
							},
						}
					},

					false => {},
				}
			},

			Stmt::Expr(Expr::If(Value), _) => {
				Collect(Value.then_branch.stmts.as_slice(), Names)?;

				if let Some((_, Else)) = &Value.else_branch {
					Collect_Else(Else, Names)?;
				}
			},

			_ => {},
		}
	}

	Ok(())
}

/// Collect from the `else` arm of a generated branch.
fn Collect_Else(
	Expression:&Expr,

	Names:&mut Vec<String>,
) -> Result<(), Vec<String>> {
	match Expression {
		Expr::If(Value) => {
			Collect(Value.then_branch.stmts.as_slice(), Names)?;

			if let Some((_, Else)) = &Value.else_branch {
				Collect_Else(Else, Names)?;
			}

			Ok(())
		},

		Expr::Block(Value) => Collect(Value.block.stmts.as_slice(), Names),

		_ => Ok(()),
	}
}

/// One named function in a file.
fn Function<'a>(Source:&'a File, Name:&str) -> Option<&'a syn::ItemFn> {
	for Each in &Source.items {
		match Each {
			Item::Fn(Value) => {
				match Value.sig.ident.to_string() == Name {
					true => return Some(Value),

					false => {},
				}
			},

			_ => {},
		}
	}

	None
}

/// The outer `match MethodName` of one block.
fn Find<'a>(Statements:&'a [Stmt]) -> Option<&'a syn::ExprMatch> {
	for Each in Statements {
		match Each {
			Stmt::Expr(Expr::Match(Value), _) => {
				match IsMethod(&Value.expr, "MethodName") {
					true => return Some(Value),

					false => {},
				}
			},

			_ => {},
		}
	}

	None
}

/// The predicate forms one `Matches` body states.
fn Forms(Statements:&[Stmt]) -> Vec<Predicate::Enum> {
	match Find(Statements) {
		Some(Value) => {
			let mut Forms:Vec<Predicate::Enum> = Vec::new();

			for Arm in &Value.arms {
				match &*Arm.body {
					Expr::Lit(Value) => {
						match &Value.lit {
							Lit::Bool(Bool) => {
								match Bool.value {
									true => {
										Forms.extend(
											Patterns(&Arm.pat)
												.into_iter()
												.map(Predicate::Enum::Exact),
										)
									},

									false => {},
								}
							},

							_ => {},
						}
					},

					_ => {},
				}
			}

			Forms
		},

		None => {
			match Statements.last() {
				Some(Stmt::Expr(Value, _)) => ExprForms(Value),

				_ => vec![Predicate::Enum::Other("no predicate".to_string())],
			}
		},
	}
}

/// The predicate forms one expression states, when the predicate is not a
/// match.
fn ExprForms(Expression:&Expr) -> Vec<Predicate::Enum> {
	match Expression {
		Expr::Paren(Each) => ExprForms(&Each.expr),

		Expr::Binary(Each) => {
			match Each.op {
				syn::BinOp::Or(_) => {
					let mut Forms = ExprForms(&Each.left);

					Forms.extend(ExprForms(&Each.right));

					Forms
				},

				syn::BinOp::Eq(_) => {
					match (
						IsMethod(&Each.left, "MethodName"),
						Literal(&Each.right),
					) {
						(true, Some(Text)) => {
							vec![Predicate::Enum::Exact(Text)]
						},

						_ => {
							match (
								IsMethod(&Each.right, "MethodName"),
								Literal(&Each.left),
							) {
								(true, Some(Text)) => {
									vec![Predicate::Enum::Exact(Text)]
								},

								_ => {
									vec![Predicate::Enum::Other(Text(
										Expression,
									))]
								},
							}
						},
					}
				},

				_ => vec![Predicate::Enum::Other(Text(Expression))],
			}
		},

		Expr::MethodCall(Each) => {
			match (Each.method.to_string().as_str(), Each.args.first()) {
				("starts_with", Some(Value)) => {
					match Literal(Value) {
						Some(Text) => vec![Predicate::Enum::Prefix(Text)],

						None => vec![Predicate::Enum::Other(Text(Expression))],
					}
				},

				("ends_with", Some(Value)) => {
					match Literal(Value) {
						Some(Text) => vec![Predicate::Enum::Suffix(Text)],

						None => vec![Predicate::Enum::Other(Text(Expression))],
					}
				},

				_ => vec![Predicate::Enum::Other(Text(Expression))],
			}
		},

		_ => vec![Predicate::Enum::Other(Text(Expression))],
	}
}

/// The operation literals one `CreateEffect` body implements.
fn Arms(Statements:&[Stmt]) -> Vec<String> {
	match Find(Statements) {
		Some(Value) => {
			let mut Operations:Vec<String> = Vec::new();

			for Arm in &Value.arms {
				Operations.extend(Patterns(&Arm.pat));
			}

			Operations
		},

		None => Vec::new(),
	}
}

/// The string literals one pattern names.
fn Patterns(Pattern:&Pat) -> Vec<String> {
	match Pattern {
		Pat::Lit(Each) => {
			match &Each.lit {
				Lit::Str(Value) => vec![Value.value()],

				_ => Vec::new(),
			}
		},

		Pat::Or(Each) => Each.cases.iter().flat_map(Patterns).collect(),

		Pat::Paren(Each) => Patterns(&Each.pat),

		_ => Vec::new(),
	}
}

/// Whether an expression is the named binding.
fn IsMethod(Expression:&Expr, Name:&str) -> bool {
	match Expression {
		Expr::Path(Each) => {
			match Each.path.segments.last() {
				Some(Value) => Value.ident.to_string() == Name,

				None => false,
			}
		},

		_ => false,
	}
}

/// The string literal an expression is, when it is one.
fn Literal(Expression:&Expr) -> Option<String> {
	match Expression {
		Expr::Lit(Each) => {
			match &Each.lit {
				Lit::Str(Value) => Some(Value.value()),

				_ => None,
			}
		},

		_ => None,
	}
}

/// The source text of one expression, for an unclassified form.
fn Text(Expression:&Expr) -> String {
	use quote::ToTokens;

	Expression.to_token_stream().to_string()
}
