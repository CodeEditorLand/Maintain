//! # Derive::Editor::Lower::Operator::Logic_: The connective one logical operator names.
//!
//! ## Contract
//!
//! - `Fn`: The connective one logical operator names.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Operator`; the parent module owns the
//!   shared contract.

/// The connective one logical operator names.
pub(crate) fn Fn(Operator:ast::LogicalOperator) -> Result<Logic, Refusal> {

	match Operator {
		ast::LogicalOperator::And => {
			Ok(crate::Derive::Editor::Project::Expression::Logic::Enum::And)
		},

		ast::LogicalOperator::Or => {
			Ok(crate::Derive::Editor::Project::Expression::Logic::Enum::Or)
		},

		_ => {
			Err(Refusal::New(
				"a logical operator other than `&&` or `||` is outside the P0 \
				 vocabulary",
			))
		},
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Derive::Editor::{
	Lower::Contract::Refusal::Struct as Refusal,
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
