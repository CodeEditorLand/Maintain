//! # Derive::Editor::Lower::Expression::Record: Lower one object literal into a record.
//!
//! ## Contract
//!
//! - `Fn`: Lower one object literal into a record.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Expression`; the parent module owns the shared contract.

/// Lower one object literal into a record.
///
/// Only plain named properties are accepted: a spread or an accessor would
/// make the literal's shape depend on a value this layer cannot see.
pub(crate) fn Fn(
	Object:&ast::ObjectExpression<'_>,

	Scope:&Scope,
) -> Result<Expression, Refusal> {
	let mut Field = Vec::with_capacity(Object.properties.len());

	for Each in &Object.properties {
		let Property = match Each {
			ast::ObjectPropertyKind::ObjectProperty(Property) => Property,

			_ => {
				return Err(Refusal::New(
					"a spread or accessor in an object literal is outside the \
					 P0 vocabulary",
				));
			},
		};

		Field.push(RecordField {
			Name:match &Property.key {
				ast::PropertyKey::StaticIdentifier(Identifier) => {
					Identifier.name.as_str().to_string()
				},

				_ => {
					return Err(Refusal::New(
						"an object literal key that is not a plain name is \
					 outside the P0 vocabulary",
					));
				},
			},
			Value:Value_(&Property.value, Scope)?,
		});
	}

	Ok(crate::Derive::Editor::Project::Expression::Expression::Enum::Record { Field })
}

use oxc_ast::ast;

use crate::Derive::Editor::Project::Expression::Arithmetic::Enum as Arithmetic;
use crate::Derive::Editor::Project::Expression::Comparison::Enum as Comparison;
use crate::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use crate::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use crate::Derive::Editor::Project::Expression::Intrinsic::Enum as Intrinsic;
use crate::Derive::Editor::Project::Expression::Logic::Enum as Logic;
use crate::Derive::Editor::Project::Model::RecordField::Struct as RecordField;

use crate::Derive::Editor::Lower::Contract::Refusal::Struct as Refusal;

use crate::Derive::Editor::Lower::Contract::Scope::Struct as Scope;

use crate::Derive::Editor::Lower::Statement::Value_::Fn as Value_;
