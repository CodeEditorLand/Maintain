//! # DeriveEditor::Editor::Lower::Operator::Logic_: The connective one logical operator names.
//!
//! ## Contract
//!
//! - `Fn`: The connective one logical operator names.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Operator`; the parent module
//!   owns the shared contract.

/// The connective one logical operator names.
pub fn Fn(Operator: ast::LogicalOperator) -> Result<Logic, Refusal> {
	match Operator {
		ast::LogicalOperator::And => {
			Ok(crate::Editor::Project::Expression::Logic::ExpressionLogic::And)
		},

		ast::LogicalOperator::Or => {
			Ok(crate::Editor::Project::Expression::Logic::ExpressionLogic::Or)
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
	Lower::Contract::Refusal::ContractRefusal as Refusal,
	Project::Expression::{
		Expression::ExpressionExpression as Expression,
		Logic::ExpressionLogic as Logic,
	},
};
