//! # Derive::Registration::Extract: read service registrations
//!
//! ## What this is
//!
//! Walks a TypeScript module for `registerSingleton(Service, Implementation,
//! InstantiationType.X)` and records each as a service registration.
//!
//! ## Why it exists
//!
//! The container's registrations are the seams an intervention can use. Reading
//! them from source gives Maintain a boundary inventory without interpreting a
//! single implementation.
//!
//! ## What it refuses
//!
//! - A resolved type: the arguments are read as written, not as the compiler
//!   would resolve them.
//! - A guessed record: a call whose first two arguments are not names yields
//!   nothing rather than a partial row.

use oxc_ast::ast;

use super::Project::Service;
use crate::Derive::Editor::Parse;

/// Read every service registration in one module.
pub fn Fn(Text:&str, Path:&str) -> Result<Vec<Service::Struct>, Vec<String>> {
	Parse::Fn(Text, Path, Extractor)
}

/// Count what one pass saw, read, and could not read.
pub fn Receipt(
	Text:&str,

	Path:&str,
) -> Result<super::Project::Receipt::Struct, Vec<String>> {
	let Candidate = Parse::Fn(Text, Path, Counter)?;

	let Recognized = Fn(Text, Path)?.len() as u32;

	let Candidate = Candidate as u32;

	Ok(super::Project::Receipt::Struct {
		Candidate,

		Recognized,

		Unsupported:Candidate.saturating_sub(Recognized),
	})
}

/// The candidate-counting pass.
struct Counter;

impl Parse::Visit<usize> for Counter {
	fn Fn(&self, Program:&ast::Program<'_>) -> Result<usize, Vec<String>> {
		let mut Total = 0usize;

		for Each in &Program.body {
			CountStatement(Each, &mut Total);
		}

		Ok(Total)
	}
}

/// Count candidates in one statement.
fn CountStatement(Value:&ast::Statement<'_>, Total:&mut usize) {
	match Value {
		ast::Statement::ExpressionStatement(Each) => {
			CountExpression(&Each.expression, Total)
		},

		ast::Statement::FunctionDeclaration(Each) => CountBody(Each, Total),

		ast::Statement::ExportNamedDeclaration(Each) => {
			match &Each.declaration {
				Some(ast::Declaration::FunctionDeclaration(Value)) => {
					CountBody(Value, Total)
				},

				_ => {},
			}
		},

		_ => {},
	}
}

/// Count candidates in one function body.
fn CountBody(Value:&ast::Function<'_>, Total:&mut usize) {
	let Block = match &Value.body {
		Some(Each) => Each,

		None => return,
	};

	for Each in &Block.statements {
		CountStatement(Each, Total);
	}
}

/// Count candidates in one expression.
fn CountExpression(Value:&ast::Expression<'_>, Total:&mut usize) {
	let Call = match Value {
		ast::Expression::CallExpression(Each) => Each,

		_ => return,
	};

	match Callee(&Call.callee) {
		Some("registerSingleton") => {
			*Total += 1;
		},

		Some("set") => {
			match Member(&Call.callee) {
				Some("services") => {
					*Total += 1;
				},

				_ => {},
			}
		},

		_ => {},
	}
}

/// The registration selection pass.
struct Extractor;

impl Parse::Visit<Vec<Service::Struct>> for Extractor {
	fn Fn(
		&self,

		Program:&ast::Program<'_>,
	) -> Result<Vec<Service::Struct>, Vec<String>> {
		let mut Out:Vec<Service::Struct> = Vec::new();

		for Each in &Program.body {
			Statement(Each, &mut Out);
		}

		Ok(Out)
	}
}

/// Walk one statement.
fn Statement(Value:&ast::Statement<'_>, Out:&mut Vec<Service::Struct>) {
	match Value {
		ast::Statement::ExpressionStatement(Each) => {
			Expression(&Each.expression, Out)
		},

		// Registrations are usually inside a setup function, not at file scope.
		ast::Statement::FunctionDeclaration(Each) => Body(Each, Out),

		ast::Statement::ExportNamedDeclaration(Each) => {
			match &Each.declaration {
				Some(ast::Declaration::FunctionDeclaration(Value)) => {
					Body(Value, Out)
				},

				_ => {},
			}
		},

		_ => {},
	}
}

/// Walk one function body.
fn Body(Value:&ast::Function<'_>, Out:&mut Vec<Service::Struct>) {
	let Block = match &Value.body {
		Some(Each) => Each,

		None => return,
	};

	for Each in &Block.statements {
		Statement(Each, Out);
	}
}

/// Walk one expression, recording registrations.
fn Expression(Value:&ast::Expression<'_>, Out:&mut Vec<Service::Struct>) {
	match Value {
		ast::Expression::CallExpression(Each) => {
			match Callee(&Each.callee) {
				// `registerSingleton(Service, Implementation,
				// InstantiationType.X)`
				Some(Name) if Name == "registerSingleton" => {
					Record(Each, Out, "Singleton")
				},

				// `services.set(Service, Instance)` - a collection binding,
				// which is a different edge from a singleton registration and
				// must not be folded into one.
				Some(Name) if Name == "set" => {
					match Member(&Each.callee) {
						Some(Object) if Object == "services" => {
							Record(Each, Out, "Collection")
						},

						_ => {},
					}
				},

				_ => {},
			}
		},

		_ => {},
	}
}

/// The object an expression is a member of, when it is one.
fn Member<'a>(Value:&'a ast::Expression<'a>) -> Option<&'a str> {
	match Value {
		ast::Expression::StaticMemberExpression(Each) => {
			match &Each.object {
				ast::Expression::Identifier(Object) => {
					Some(Object.name.as_str())
				},

				_ => None,
			}
		},

		_ => None,
	}
}

/// Record one registration call.
fn Record(
	Each:&ast::CallExpression<'_>,

	Out:&mut Vec<Service::Struct>,

	Kind:&str,
) {
	let Service = match Each.arguments.first().and_then(Name) {
		Some(Each) => Each,

		None => return,
	};

	let Implementation = match Each.arguments.get(1).and_then(Name) {
		Some(Each) => Each,

		None => return,
	};

	let Lifecycle = match Each.arguments.get(2).and_then(Name) {
		Some(Each) => {
			match Each.rsplit('.').next() {
				Some(Each) => Each.to_string(),

				None => return,
			}
		},

		// A `services.set` call states no lifecycle because the instance
		// already exists; a `registerSingleton` with no third argument does not
		// state one either, and conflating the two would invent a fact.
		None => {
			match Kind {
				"Collection" => "Instance".to_string(),

				_ => "Unspecified".to_string(),
			}
		},
	};

	Out.push(Service::Struct {
		Service,

		Implementation,

		Lifecycle,

		Kind:Kind.to_string(),
	});
}

/// The name a callee expression denotes.
fn Callee<'a>(Value:&'a ast::Expression<'a>) -> Option<&'a str> {
	match Value {
		ast::Expression::Identifier(Each) => Some(Each.name.as_str()),

		ast::Expression::StaticMemberExpression(Each) => {
			Some(Each.property.name.as_str())
		},

		_ => None,
	}
}

/// The name an argument denotes, qualified when it is a member expression.
fn Name(Value:&ast::Argument<'_>) -> Option<String> {
	match Value {
		ast::Argument::Identifier(Each) => Some(Each.name.to_string()),

		ast::Argument::StaticMemberExpression(Each) => {
			let Object = match &Each.object {
				ast::Expression::Identifier(Value) => Value.name.to_string(),

				_ => return None,
			};

			Some(format!("{Object}.{}", Each.property.name))
		},

		_ => None,
	}
}
