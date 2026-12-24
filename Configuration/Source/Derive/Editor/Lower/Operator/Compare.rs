//! # Derive::Editor::Lower::Operator::Compare: The comparison one binary operator names.
//!
//! ## Contract
//!
//! - `Fn`: The comparison one binary operator names.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Operator`; the parent module owns the shared contract.

use oxc_ast::ast;

use crate::Derive::Editor::Project::Expression::Arithmetic::Enum as Arithmetic;
use crate::Derive::Editor::Project::Expression::Comparison::Enum as Comparison;
use crate::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use crate::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use crate::Derive::Editor::Project::Expression::Intrinsic::Enum as Intrinsic;
use crate::Derive::Editor::Project::Expression::Logic::Enum as Logic;
use crate::Derive::Editor::Project::Model::RecordField::Struct as RecordField;

use crate::Derive::Editor::Lower::Contract::Refusal::Struct as Refusal;

/// The comparison one binary operator names.
pub(crate) fn Fn(Operator:ast::BinaryOperator) -> Result<Comparison, Refusal> {
	match Operator {
		ast::BinaryOperator::LessThan => Ok(crate::Derive::Editor::Project::Expression::Comparison::Enum::LessThan),

		ast::BinaryOperator::LessEqualThan => Ok(crate::Derive::Editor::Project::Expression::Comparison::Enum::LessThanOrEqual),

		ast::BinaryOperator::GreaterThan => Ok(crate::Derive::Editor::Project::Expression::Comparison::Enum::GreaterThan),

		ast::BinaryOperator::GreaterEqualThan => {
			Ok(crate::Derive::Editor::Project::Expression::Comparison::Enum::GreaterThanOrEqual)
		},

		ast::BinaryOperator::StrictEquality => Ok(crate::Derive::Editor::Project::Expression::Comparison::Enum::StrictEqual),

		ast::BinaryOperator::StrictInequality => Ok(crate::Derive::Editor::Project::Expression::Comparison::Enum::StrictNotEqual),

		ast::BinaryOperator::Equality => Ok(crate::Derive::Editor::Project::Expression::Comparison::Enum::Equal),

		ast::BinaryOperator::Inequality => Ok(crate::Derive::Editor::Project::Expression::Comparison::Enum::NotEqual),

		_ => {
			Err(Refusal::New(
				"a binary operator other than a comparison is outside the P0 \
				 vocabulary",
			))
		},
	}
}
