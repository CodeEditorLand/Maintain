//! # Derive::Editor::Lower::Statement::Update_: Lower one loop update: an increment, a decrement, or an assignment.
//!
//! ## Contract
//!
//! - `Fn`: Lower one loop update: an increment, a decrement, or an assignment.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Statement`; the parent module owns the shared contract.

/// Lower one loop update: an increment, a decrement, or an assignment.
pub(crate) fn Fn(
	Value:&ast::Expression<'_>,

	Scope:&Scope,
) -> Result<Vec<Instruction>, Refusal> {
	let Update = match Value {
		ast::Expression::UpdateExpression(Update) => Update,

		_ => return Assign(Value, Scope),
	};

	let Name = match &Update.argument {
		ast::SimpleAssignmentTarget::AssignmentTargetIdentifier(Identifier) => {
			Identifier.name.as_str().to_string()
		},

		_ => {
			return Err(Refusal::New(
				"a loop update on a target that is not a local name is \
				 outside the P0 vocabulary",
			));
		},
	};

	match Scope.Local.contains_key(&Name) {
		true => {},

		false => {
			return Err(Refusal::New(format!(
				"`{Name}` is updated without being declared in this block"
			)));
		},
	}

	Ok(vec![crate::Derive::Editor::Project::Expression::Instruction::Enum::Assign {
		Name:Name.clone(),

		Value:crate::Derive::Editor::Project::Expression::Expression::Enum::Arithmetic {
			Operator:match Update.operator {
				ast::UpdateOperator::Increment => crate::Derive::Editor::Project::Expression::Arithmetic::Enum::SaturatingAdd,

				ast::UpdateOperator::Decrement => {
					crate::Derive::Editor::Project::Expression::Arithmetic::Enum::SaturatingSubtract
				},
			},

			Left:Box::new(crate::Derive::Editor::Project::Expression::Expression::Enum::Local { Name }),

			Right:Box::new(crate::Derive::Editor::Project::Expression::Expression::Enum::Number { Value:1 }),
		},
	}])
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

use crate::Derive::Editor::Lower::Contract::Number::Const as Number;

use crate::Derive::Editor::Lower::Statement::Assign::Fn as Assign;
