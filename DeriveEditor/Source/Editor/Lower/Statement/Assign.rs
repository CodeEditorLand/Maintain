//! # DeriveEditor::Editor::Lower::Statement::Assign: Lower one assignment statement.
//!
//! ## Contract
//!
//! - `Fn`: Lower one assignment statement.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Statement`; the parent module
//!   owns the shared contract.

/// Lower one assignment statement.
///
/// Only `=` to a local declared in the same block is accepted. A compound
/// assignment is arithmetic with an implicit read, and a property assignment
/// mutates a value this vocabulary has no mutation rule for.
pub fn Fn(
	Value: &ast::Expression<'_>,

	Scope: &Scope,
) -> Result<Vec<Instruction>, Refusal> {
	let Assignment = match Value {
		ast::Expression::AssignmentExpression(Assignment) => Assignment,

		_ => {
			return Err(Refusal::New(
				"an expression statement that is not an assignment is outside \
				 the P0 vocabulary",
			));
		},
	};

	match Assignment.operator {
		ast::AssignmentOperator::Assign => {},

		_ => {
			return Err(Refusal::New(
				"a compound assignment is outside the P0 vocabulary: it is an \
				 arithmetic read and a write in one node",
			));
		},
	}

	let Name = match &Assignment.left {
		ast::AssignmentTarget::AssignmentTargetIdentifier(Identifier) => {
			Identifier.name.as_str().to_string()
		},

		_ => {
			return Err(Refusal::New(
				"an assignment target that is not a local name is outside the \
				 P0 vocabulary",
			));
		},
	};

	match Scope.Local.contains_key(&Name) {
		true => {},

		false => {
			return Err(Refusal::New(format!(
				"`{Name}` is assigned without being declared in this block"
			)));
		},
	}

	Ok(vec![crate::Editor::Project::Expression::Instruction::ExpressionInstruction::Assign {
		Name,
		Value:Value_(&Assignment.right, Scope)?,
	}])
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Editor::{
	Lower::{
		Contract::{
			Refusal::ContractRefusal as Refusal,
			Scope::ContractScopeRow as Scope,
		},
		Statement::Value_::Fn as Value_,
	},
	Project::Expression::{
		Expression::ExpressionExpression as Expression,
		Instruction::ExpressionInstruction as Instruction,
	},
};
