//! # Derive::Diff::Extract: read the selectable diff backends
//!
//! ## What this is
//!
//! Finds the `linesDiffComputers` object literal and records each member as a
//! selectable realization, counting the members it could not read.
//!
//! ## Why it exists
//!
//! R16's central finding is that upstream already separates contract,
//! realization, selection and fallback for diff. Reading the factory gives Land
//! that architecture as a fact instead of a design proposal.
//!
//! ## What it refuses
//!
//! - A guessed body: the producing expression's form is recorded, not its
//!   behaviour.
//! - A missing object: an absent factory yields nothing rather than an error.
//! - A second traversal: one parse produces both the records and the counts, so
//!   they cannot disagree.

use FactoryMacro::T;
use oxc_ast::ast;

use super::Project::{Realization, Receipt};
use crate::Derive::Editor::Parse;

/// What one pass produced.
pub struct Found {
	/// The realizations it understood.
	pub Records:Vec<Realization::Struct>,

	/// Every member of the factory object, readable or not.
	pub Candidate:u32,
}

/// Read every selectable realization in one module.
pub fn Fn(
	Text:&str,

	Path:&str,
) -> Result<Vec<Realization::Struct>, Vec<String>> {
	Parse::Fn(Text, Path, Extractor).map(|Each| Each.Records)
}

/// Count what one pass saw and what it could read.
///
/// Coverage is counted at the **member** level, so a factory with four members
/// of which one is unreadable reports `4 / 3 / 1` - not "everything is fine"
/// because the declaration was found.
pub fn Receipt(Text:&str, Path:&str) -> Result<Receipt::Struct, Vec<String>> {
	let Each = Parse::Fn(Text, Path, Extractor)?;

	let Recognized = Each.Records.len() as u32;

	Ok(Receipt::Struct {
		Candidate:Each.Candidate,

		Recognized,

		Unsupported:Each.Candidate.saturating_sub(Recognized),
	})
}

/// The realization selection pass.
struct Extractor;

impl Parse::Visit<Found> for Extractor {
	fn Fn(&self, Program:&ast::Program<'_>) -> Result<Found, Vec<String>> {
		let mut Out = Found { Records:Vec::new(), Candidate:0 };

		for Each in &Program.body {
			Statement(Each, &mut Out);
		}

		Ok(Out)
	}
}

/// Walk one statement for the factory object.
fn Statement(Value:&ast::Statement<'_>, Out:&mut Found) {
	match Value {
		ast::Statement::VariableDeclaration(Value) => Declarations(Value, Out),

		// `export const linesDiffComputers = {...}` - the declaration is
		// wrapped in an export node, so matching only the bare statement finds
		// nothing.
		ast::Statement::ExportDeclaration(Value) => {
			match &Value.declaration {
				ast::Declaration::VariableDeclaration(Value) => {
					Declarations(Value, Out)
				},

				_ => {},
			}
		},

		_ => {},
	}
}

/// Walk the declarators of one variable declaration.
fn Declarations(Value:&ast::VariableDeclaration<'_>, Out:&mut Found) {
	for Declarator in &Value.declarations {
		match &Declarator.id {
			ast::BindingPattern::BindingIdentifier(Ident)
				if Ident.name == "linesDiffComputers" =>
			{
				let Init = match &Declarator.init {
					Some(Each) => Each,

					None => continue,
				};

				match Unwrap(Init) {
					ast::Expression::ObjectExpression(Object) => {
						Members(&Object.properties, Out)
					},

					_ => {},
				}
			},

			_ => {},
		}
	}
}

/// Strip the wrappers a TypeScript initializer carries.
///
/// `satisfies`, `as` and parentheses are transparent for finding the object
/// literal; none of them changes which members the literal declares.
fn Unwrap<'a>(Value:&'a ast::Expression<'a>) -> &'a ast::Expression<'a> {
	match Value {
		ast::Expression::TSSatisfiesExpression(Each) => {
			Unwrap(&Each.expression)
		},

		ast::Expression::TSAsExpression(Each) => Unwrap(&Each.expression),

		ast::Expression::ParenthesizedExpression(Each) => {
			Unwrap(&Each.expression)
		},

		_ => Value,
	}
}

/// Record each member of the factory object.
fn Members(Properties:&[ast::ObjectPropertyKind<'_>], Out:&mut Found) {
	for Each in Properties {
		let Property = match Each {
			ast::ObjectPropertyKind::ObjectProperty(Value) => Value,

			_ => continue,
		};

		// Every member is a candidate, whether or not its shape is readable.
		Out.Candidate += 1;

		let Name = match &Property.key {
			ast::PropertyKey::StaticIdentifier(Ident) => Ident.name.to_string(),

			ast::PropertyKey::StringLiteral(Text) => {
				T!(Text.value.as_str() |> Map(|Each| Each.to_string()) |> Default)
			},

			_ => continue,
		};

		let Expression = Form(&Property.value);

		// An unrecognised producing expression is a member seen but not read,
		// which is exactly what the unsupported count exists to report.
		if Expression == "Other" {
			continue;
		}

		Out.Records.push(Realization::Struct { Name, Expression });
	}
}

/// The form of the producing expression.
fn Form(Value:&ast::Expression<'_>) -> String {
	match Value {
		ast::Expression::ArrowFunctionExpression(_) => "Arrow".to_string(),

		ast::Expression::CallExpression(_) => "Call".to_string(),

		ast::Expression::NewExpression(_) => "New".to_string(),

		_ => "Other".to_string(),
	}
}
