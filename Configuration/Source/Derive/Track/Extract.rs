//! # Derive::Track::Extract: the dispatcher and its domains, read structurally
//!
//! ## What this is
//!
//! Reads `CreateEffectForRequest.rs` for the ordered `Try!` sequence, then each
//! domain module for the predicate its `Matches` states and the operations its
//! `CreateEffect` implements.
//!
//! ## Why it exists
//!
//! The dispatcher's behaviour is the interaction of three lists, and reading
//! them by eye is how they drifted. Parsing the outer match on the method name
//! gives the implemented set exactly; reading the predicate gives the claimed
//! set; the `Try!` order gives precedence. `Compare` then states the two
//! disagreements the dispatcher can act on.
//!
//! ## What it refuses
//!
//! - A textual scan: only the outer `match MethodName` is read, so a nested
//!   handler-internal match cannot be mistaken for an external operation.
//! - A widened predicate: an unclassified form becomes `Other`, never a prefix.
//! - A silent miss: a missing function or file is an error naming what was
//!   looked for.
//!
//! Implementation detail: `Order`, `Function`, `Find`, `Forms`, `Patterns`,
//! `IsMethod`, `Literal` and `Text` are used by `Fn` and `Compare` alone.

use std::path::Path;

use syn::{Expr, File, Item, Lit, Pat, Stmt};

use super::Project::{Domain, Predicate, Selection};

/// Read one Track dispatcher and its domain modules.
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

		// The pool reports its own failure - a panicking worker - in its own
		// vocabulary; this pass reports every failure as a line a reader can
		// act on, so the cause is carried across as one.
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
		Order:0,

		Predicate,

		Operation,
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
			Domain:Domain.Name.clone(),

			Claimed,

			Implemented,

			Unimplemented,

			Unclaimed,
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
	let Text = match std::fs::read_to_string(Path) {
		Ok(Each) => Each,

		Err(Each) => {
			return Err(vec![format!("{}: {Each}", Path.display())]);
		},
	};

	match syn::parse_file(&Text) {
		Ok(Each) => Ok(Each),

		Err(Each) => Err(vec![format!("{}: {Each}", Path.display())]),
	}
}

/// The `Try!` sequence, in source order.
fn Order(Source:&File) -> Result<Vec<String>, Vec<String>> {
	let Function = match Function(Source, "Fn") {
		Some(Each) => Each,

		None => {
			return Err(vec![
				"the dispatcher has no `Fn` function".to_string(),
			]);
		},
	};

	let mut Names:Vec<String> = Vec::new();

	for Each in &Function.block.stmts {
		match Each {
			Stmt::Macro(Value) => {
				let Attempt = Value.mac.path.is_ident("Try")
					|| Value.mac.path.is_ident("TryDeclining");

				match Attempt {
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

			_ => {},
		}
	}

	match Names.is_empty() {
		true => Err(vec!["the dispatcher has no `Try!` sequence".to_string()]),

		false => Ok(Names),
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
