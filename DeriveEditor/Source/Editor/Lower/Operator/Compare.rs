//! # DeriveEditor::Editor::Lower::Operator::Compare: The comparison one binary operator names.
//!
//! ## Contract
//!
//! - `Fn`: The comparison one binary operator names.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Operator`; the parent module owns the
//!   shared contract.

/// The comparison one binary operator names.
pub fn Fn(Operator:ast::BinaryOperator) -> Result<Comparison, Refusal> {

	match Operator {
		ast::BinaryOperator::LessThan => Ok(crate::Editor::Project::Expression::Comparison::ExpressionComparison::LessThan),

		ast::BinaryOperator::LessEqualThan => Ok(crate::Editor::Project::Expression::Comparison::ExpressionComparison::LessThanOrEqual),

		ast::BinaryOperator::GreaterThan => Ok(crate::Editor::Project::Expression::Comparison::ExpressionComparison::GreaterThan),

		ast::BinaryOperator::GreaterEqualThan => {
			Ok(crate::Editor::Project::Expression::Comparison::ExpressionComparison::GreaterThanOrEqual)
		},

		ast::BinaryOperator::StrictEquality => Ok(crate::Editor::Project::Expression::Comparison::ExpressionComparison::StrictEqual),

		ast::BinaryOperator::StrictInequality => Ok(crate::Editor::Project::Expression::Comparison::ExpressionComparison::StrictNotEqual),

		ast::BinaryOperator::Equality => Ok(crate::Editor::Project::Expression::Comparison::ExpressionComparison::Equal),

		ast::BinaryOperator::Inequality => Ok(crate::Editor::Project::Expression::Comparison::ExpressionComparison::NotEqual),

		_ => {
			Err(Refusal::New(
				"a binary operator other than a comparison is outside the P0 \
				 vocabulary",
			))
		},
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Editor::{
	Lower::Contract::Refusal::ContractRefusal as Refusal,
	Project::Expression::{
		Comparison::ExpressionComparison as Comparison,
		Expression::ExpressionExpression as Expression,
	},
};
