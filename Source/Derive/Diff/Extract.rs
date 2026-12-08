//! # Derive::Diff::Extract: read the selectable diff backends
//!
//! ## What this is
//!
//! Finds the `linesDiffComputers` object literal and records each member as a
//! selectable realization.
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

use oxc_ast::ast;

use super::Project::Realization;
use crate::Derive::Editor::Parse;

/// Read every selectable realization in one module.
pub fn Fn(
	Text:&str,
	Path:&str,
) -> Result<Vec<Realization::Struct>, Vec<String>> {
	Parse::Fn(Text, Path, Extractor)
}

/// Count what one pass saw and what it could read.
///
/// The candidate is the factory declaration itself: if the name is present but
/// no members are read, the extractor is broken rather than the source empty -
/// which is exactly the failure this record exists to expose.
pub fn Receipt(
	Text:&str,
	Path:&str,
) -> Result<super::Project::Receipt::Struct, Vec<String>> {
	let Candidate = Parse::Fn(Text, Path, Seeker)? as u32;

	let Recognized = Fn(Text, Path)?.len() as u32;

	Ok(super::Project::Receipt::Struct {
		Candidate,

		Recognized,

		Unsupported:match Candidate > 0 && Recognized == 0 {
			true => 1,

			false => 0,
		},
	})
}

/// The declaration-seeking pass: counts the factory, not its members.
struct Seeker;

impl Parse::Visit<usize> for Seeker {
	fn Fn(&self, Program:&ast::Program<'_>) -> Result<usize, Vec<String>> {
		let mut Total = 0usize;

		for Each in &Program.body {
			match Each {
				ast::Statement::VariableDeclaration(Value) => {
					Named(Value, &mut Total)
				},

				ast::Statement::ExportNamedDeclaration(Value) => {
					match &Value.declaration {
						Some(ast::Declaration::VariableDeclaration(Value)) => {
							Named(Value, &mut Total)
						},

						_ => {},
					}
				},

				_ => {},
			}
		}

		Ok(Total)
	}
}

/// Count a declaration of the factory by name, whatever its initializer shape.
fn Named(Value:&ast::VariableDeclaration<'_>, Total:&mut usize) {
	for Declarator in &Value.declarations {
		match &Declarator.id {
			ast::BindingPattern::BindingIdentifier(Ident)
				if Ident.name == "linesDiffComputers" =>
			{
				*Total += 1;
			},

			_ => {},
		}
	}
}

/// The realization selection pass.
struct Extractor;

impl Parse::Visit<Vec<Realization::Struct>> for Extractor {
	fn Fn(
		&self,

		Program:&ast::Program<'_>,
	) -> Result<Vec<Realization::Struct>, Vec<String>> {
		let mut Out:Vec<Realization::Struct> = Vec::new();

		for Each in &Program.body {
			Statement(Each, &mut Out);
		}

		Ok(Out)
	}
}

/// Walk one statement for the factory object.
fn Statement(Value:&ast::Statement<'_>, Out:&mut Vec<Realization::Struct>) {
	match Value {
		ast::Statement::VariableDeclaration(Value) => Declarations(Value, Out),

		// `export const linesDiffComputers = {...}` - the declaration is
		// wrapped in an export node, so matching only the bare statement finds
		// nothing.
		ast::Statement::ExportNamedDeclaration(Value) => {
			match &Value.declaration {
				Some(ast::Declaration::VariableDeclaration(Value)) => {
					Declarations(Value, Out)
				},

				_ => {},
			}
		},

		_ => {},
	}
}

/// Walk the declarators of one variable declaration.
fn Declarations(
	Value:&ast::VariableDeclaration<'_>,

	Out:&mut Vec<Realization::Struct>,
) {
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
fn Members(
	Properties:&[ast::ObjectPropertyKind<'_>],

	Out:&mut Vec<Realization::Struct>,
) {
	for Each in Properties {
		let Property = match Each {
			ast::ObjectPropertyKind::ObjectProperty(Value) => Value,

			_ => continue,
		};

		let Name = match &Property.key {
			ast::PropertyKey::StaticIdentifier(Ident) => Ident.name.to_string(),

			ast::PropertyKey::StringLiteral(Text) => Text.value.to_string(),

			_ => continue,
		};

		Out.push(Realization::Struct {
			Name,

			Expression:Form(&Property.value),
		});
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
