//! # Derive::Editor::Lower::Operator::Logic_: The connective one logical operator names.
//!
//! ## Contract
//!
//! - `Fn`: The connective one logical operator names.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Operator`; the parent module owns the shared contract.

/// The connective one logical operator names.
pub(crate) fn Fn(Operator:ast::LogicalOperator) -> Result<Logic, Refusal> {
	match Operator {
		ast::LogicalOperator::And => Ok(crate::Derive::Editor::Project::Expression::Logic::Enum::And),

		ast::LogicalOperator::Or => Ok(crate::Derive::Editor::Project::Expression::Logic::Enum::Or),

		_ => {
			Err(Refusal::New(
				"a logical operator other than `&&` or `||` is outside the P0 \
				 vocabulary",
			))
		},
	}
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
