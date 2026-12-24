//! # Derive::Editor::Lower::Expression::Unary_: Lower one unary expression.
//!
//! ## Contract
//!
//! - `Fn`: Lower one unary expression.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Expression`; the parent module owns the shared contract.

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

/// Lower one unary expression.
///
/// `!` is two different operations in TypeScript, and the operand's projected
/// type decides which: a boolean is negated, an optional is tested for absence.
/// Guessing either would compile and then disagree with the reference.
pub(crate) fn Fn(
	Unary:&ast::UnaryExpression<'_>,

	Scope:&Scope,
) -> Result<Expression, Refusal> {
	match Unary.operator {
		ast::UnaryOperator::LogicalNot => {
			let Value = Value_(&Unary.argument, Scope)?;

			match Scope.TypeOf(&Value).as_deref() {
				Some(Type) if Type.starts_with("Option:") => {
					Ok(crate::Derive::Editor::Project::Expression::Expression::Enum::IsNone { Value:Box::new(Value) })
				},

				Some("Boolean") => {
					Ok(crate::Derive::Editor::Project::Expression::Expression::Enum::Not { Value:Box::new(Value) })
				},

				_ => {
					Err(Refusal::New(
						"`!` on a value that is neither a boolean nor an \
						 optional is outside the P0 vocabulary",
					))
				},
			}
		},

		_ => {
			Err(Refusal::New(
				"a unary operator other than `!` is outside the P0 vocabulary",
			))
		},
	}
}
