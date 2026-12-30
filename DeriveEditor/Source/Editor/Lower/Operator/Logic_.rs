//! # DeriveEditor::Editor::Lower::Operator::Logic_: The connective one logical operator names.
//!
//! ## Contract
//!
//! - `Fn`: The connective one logical operator names.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Operator`; the parent module owns the
//!   shared contract.

/// The connective one logical operator names.
pub fn Fn(Operator:ast::LogicalOperator) -> Result<Logic, Refusal> {
	match Operator {
		ast::LogicalOperator::And => {
			Ok(crate::Editor::Project::Expression::Logic::Enum::And)
		},

		ast::LogicalOperator::Or => {
			Ok(crate::Editor::Project::Expression::Logic::Enum::Or)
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

use crate::Editor::{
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
