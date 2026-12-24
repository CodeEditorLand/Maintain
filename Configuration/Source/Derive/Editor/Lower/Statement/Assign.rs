//! # Derive::Editor::Lower::Statement::Assign: Lower one assignment statement.
//!
//! ## Contract
//!
//! - `Fn`: Lower one assignment statement.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Statement`; the parent module owns the shared contract.

/// Lower one assignment statement.
///
/// Only `=` to a local declared in the same block is accepted. A compound
/// assignment is arithmetic with an implicit read, and a property assignment
/// mutates a value this vocabulary has no mutation rule for.
pub(crate) fn Fn(
	Value:&ast::Expression<'_>,

	Scope:&Scope,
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

	Ok(vec![crate::Derive::Editor::Project::Expression::Instruction::Enum::Assign {
		Name,
		Value:Value_(&Assignment.right, Scope)?,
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

use crate::Derive::Editor::Lower::Statement::Value_::Fn as Value_;
