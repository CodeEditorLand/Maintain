//! # Derive::Editor::Lower::Expression::Construct: Lower `new Type(..)` into a field-ordered construction.
//!
//! ## Contract
//!
//! - `Fn`: Lower `new Type(..)` into a field-ordered construction.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Expression`; the parent module owns the shared contract.

/// Lower `new Type(..)` into a field-ordered construction.
pub(crate) fn Fn(
	New:&ast::NewExpression<'_>,

	Scope:&Scope,
) -> Result<Expression, Refusal> {
	let Name = match &New.callee {
		ast::Expression::Identifier(Identifier) => {
			Identifier.name.as_str().to_string()
		},

		_ => {
			return Err(Refusal::New(
				"`new` on an expression that is not a named type is outside \
				 the P0 vocabulary",
			));
		},
	};

	let Field = M!(Take_Some_Or(Scope.Known.get(&Name), Field, {
		return Err(Refusal::New(format!(
			"`new {Name}(..)` constructs a type this projection did not \
			 carry: only the selected type and its declared dependencies can \
			 be constructed"
		)));
	}));

	match New.arguments.len() == Field.len() {
		true => {},

		false => {
			return Err(Refusal::New(format!(
				"`new {Name}(..)` passes {} arguments but the projection \
				 declares {} fields: the field order is the only mapping the \
				 vocabulary can prove",
				New.arguments.len(),
				Field.len()
			)));
		},
	}

	let mut Argument = Vec::with_capacity(New.arguments.len());

	for Each in &New.arguments {
		Argument.push(Value_(Each.to_expression(), Scope)?);
	}

	Ok(crate::Derive::Editor::Project::Expression::Expression::Enum::Construct { Argument, Type:Name })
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
