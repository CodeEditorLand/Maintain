//! # Derive::Diff::Extract: read the selectable diff backends
//!
//! ## Contract
//!
//! - `Fn(Text, Path) -> Result<Vec<Realization::Struct>, Vec<String>>`: parses
//!   one module, finds the `linesDiffComputers` object literal and returns each
//!   readable member as a realization.
//! - `Receipt(Text, Path) -> Result<Receipt::Struct, Vec<String>>`: counts
//!   every factory member as `Candidate` and the readable ones as `Recognized`,
//!   with `Unsupported` the gap.
//! - `MUST` count coverage at the member level: a member whose expression form
//!   is unreadable stays in `Candidate` and is omitted from `Records`.
//! - Refuses a missing `linesDiffComputers` declaration by yielding no records,
//!   not an error (mechanism: empty `Vec`).
//! - Refuses to describe behaviour: only the expression form (`Arrow`, `Call`,
//!   `New`, `Other`) is recorded (mechanism: `Form`).
//!
//! ## Limits
//!
//! - Does not evaluate or describe what a backend computes.
//! - Reads only a top-level variable declaration named `linesDiffComputers`,
//!   including an `export` wrapper and `satisfies`, `as` and parenthesized
//!   wrappers.
//! - Counts only plain object-property members; a spread or other property kind
//!   is skipped before `Candidate` is incremented.
//! - A result with no `Records` cannot distinguish an absent declaration from
//!   one with no readable members.
//!
//! Cohesive mechanism: `Found`, `Fn` and `Receipt` are the one selection pass;
//! `Receipt` re-runs the same `Extractor` so records and counts agree, and the
//! private `Extractor`, `Statement`, `Declarations`, `Unwrap`, `Members` and
//! `Form` helpers serve that pass alone.

use oxc_ast::ast;

use super::Project::{Realization, Receipt};

use crate::Derive::Editor::Parse;

/// What one pass produced.
pub struct Found {

	/// The realizations it understood.
	pub Records:Vec<Realization::Struct>,

	/// Every plain object-property member of the factory object, readable or
	/// not.
	pub Candidate:u32,
}

/// Read every selectable realization in one module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, as reported by
/// `Editor::Parse::Fn`.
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
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, as reported by
/// `Editor::Parse::Fn`.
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
		let mut Out = Found { Candidate:0, Records:Vec::new() };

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
				let Init = M!(Take_Some_Or(&Declarator.init, Each, continue));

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

		// Every object-property member is a candidate, whether or not its
		// shape is readable.
		Out.Candidate += 1;

		let Name = match &Property.key {
			ast::PropertyKey::StaticIdentifier(Ident) => Ident.name.to_string(),

			ast::PropertyKey::StringLiteral(Text) => {
				M!(Text.value.as_str() |> Map(|Each| Each.to_string()) |> Default)
			},

			_ => continue,
		};

		let Expression = Form(&Property.value);

		// An unrecognised producing expression is a member seen but not read,
		// which is exactly what the unsupported count exists to report.
		if Expression == "Other" {
			continue;
		}

		Out.Records.push(Realization::Struct { Expression, Name });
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
