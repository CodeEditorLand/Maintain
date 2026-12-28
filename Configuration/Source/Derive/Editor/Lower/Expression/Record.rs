//! # Derive::Editor::Lower::Expression::Record: Lower one object literal into a record.
//!
//! ## Contract
//!
//! - `Fn`: Lower one object literal into a record.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Expression`; the parent module owns
//!   the shared contract.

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

	Ok(crate::Derive::Editor::Project::Expression::Expression::Enum::Record {
		Field,
	})
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Derive::Editor::{
	Lower::{
		Contract::{Refusal::Struct as Refusal, Scope::Struct as Scope},
		Statement::Value_::Fn as Value_,
	},
	Project::{
		Expression::{
			Arithmetic::Enum as Arithmetic,
			Comparison::Enum as Comparison,
			Expression::Enum as Expression,
			Instruction::Enum as Instruction,
			Intrinsic::Enum as Intrinsic,
			Logic::Enum as Logic,
		},
		Model::RecordField::Struct as RecordField,
	},
};
