//! # DeriveEditor::Editor::Lower::Expression::Unary_: Lower one unary expression.
//!
//! ## Contract
//!
//! - `Fn`: Lower one unary expression.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Expression`; the parent module owns
//!   the shared contract.

/// Lower one unary expression.
///
/// `!` is two different operations in TypeScript, and the operand's projected
/// type decides which: a boolean is negated, an optional is tested for absence.
/// Guessing either would compile and then disagree with the reference.
pub fn Fn(
	Unary:&ast::UnaryExpression<'_>,

	Scope:&Scope,
) -> Result<Expression, Refusal> {

	match Unary.operator {
		ast::UnaryOperator::LogicalNot => {
			let Value = Value_(&Unary.argument, Scope)?;

			match Scope.TypeOf(&Value).as_deref() {
				Some(Type) if Type.starts_with("Option:") => {
					Ok(crate::Editor::Project::Expression::Expression::ExpressionExpression::IsNone { Value:Box::new(Value) })
				},

				Some("Boolean") => {
					Ok(crate::Editor::Project::Expression::Expression::ExpressionExpression::Not { Value:Box::new(Value) })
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

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Editor::{
	Lower::{
		Contract::{
			Refusal::ContractRefusal as Refusal,
			Scope::ContractScopeRow as Scope,
		},
		Statement::Value_::Fn as Value_,
	},
	Project::Expression::Expression::ExpressionExpression,
};

use crate::Editor::Project::Expression::Expression::ExpressionExpression as Expression;
