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
		ast::BinaryOperator::LessThan => Ok(crate::Editor::Project::Expression::Comparison::Enum::LessThan),

		ast::BinaryOperator::LessEqualThan => Ok(crate::Editor::Project::Expression::Comparison::Enum::LessThanOrEqual),

		ast::BinaryOperator::GreaterThan => Ok(crate::Editor::Project::Expression::Comparison::Enum::GreaterThan),

		ast::BinaryOperator::GreaterEqualThan => {
			Ok(crate::Editor::Project::Expression::Comparison::Enum::GreaterThanOrEqual)
		},

		ast::BinaryOperator::StrictEquality => Ok(crate::Editor::Project::Expression::Comparison::Enum::StrictEqual),

		ast::BinaryOperator::StrictInequality => Ok(crate::Editor::Project::Expression::Comparison::Enum::StrictNotEqual),

		ast::BinaryOperator::Equality => Ok(crate::Editor::Project::Expression::Comparison::Enum::Equal),

		ast::BinaryOperator::Inequality => Ok(crate::Editor::Project::Expression::Comparison::Enum::NotEqual),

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
