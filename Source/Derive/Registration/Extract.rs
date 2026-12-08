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

		_ => {},
	}
}

/// Walk one expression, recording registrations.
fn Expression(Value:&ast::Expression<'_>, Out:&mut Vec<Service::Struct>) {
	match Value {
		ast::Expression::CallExpression(Each) => {
			match Callee(&Each.callee) {
				Some(Name) if Name == "registerSingleton" => Record(Each, Out),

				_ => {},
			}
		},

		_ => {},
	}
}

/// Record one `registerSingleton` call.
fn Record(Each:&ast::CallExpression<'_>, Out:&mut Vec<Service::Struct>) {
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

		None => return,
	};

	Out.push(Service::Struct { Service, Implementation, Lifecycle });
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
