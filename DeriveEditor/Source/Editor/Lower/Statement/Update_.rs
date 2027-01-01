//! # DeriveEditor::Editor::Lower::Statement::Update_: Lower one loop update: an increment, a decrement, or an assignment.
//!
//! ## Contract
//!
//! - `Fn`: Lower one loop update: an increment, a decrement, or an assignment.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Statement`; the parent module
//!   owns the shared contract.

/// Lower one loop update: an increment, a decrement, or an assignment.
pub fn Fn(
	Value: &ast::Expression<'_>,

	Scope: &Scope,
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

	Ok(vec![crate::Editor::Project::Expression::Instruction::ExpressionInstruction::Assign {
		Name:Name.clone(),

		Value:crate::Editor::Project::Expression::Expression::ExpressionExpression::Arithmetic {
			Operator:match Update.operator {
				ast::UpdateOperator::Increment => crate::Editor::Project::Expression::Arithmetic::ExpressionArithmetic::SaturatingAdd,

				ast::UpdateOperator::Decrement => {
					crate::Editor::Project::Expression::Arithmetic::ExpressionArithmetic::SaturatingSubtract
				},
			},

			Left:Box::new(crate::Editor::Project::Expression::Expression::ExpressionExpression::Local { Name }),

			Right:Box::new(crate::Editor::Project::Expression::Expression::ExpressionExpression::Number { Value:1 }),
		},
	}])
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Editor::{
	Lower::{
		Contract::{
			Number::Const as Number,
			Refusal::ContractRefusal as Refusal,
			Scope::ContractScopeRow as Scope,
		},
		Statement::Assign::Fn as Assign,
	},
	Project::Expression::{
		Arithmetic::ExpressionArithmetic as Arithmetic,
		Expression::ExpressionExpression as Expression,
		Instruction::ExpressionInstruction as Instruction,
	},
};
