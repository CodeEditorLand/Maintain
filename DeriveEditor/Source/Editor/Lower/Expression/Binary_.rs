//! # DeriveEditor::Editor::Lower::Expression::Binary_: Lower one binary expression.
//!
//! ## Contract
//!
//! - `Fn`: Lower one binary expression.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Expression`; the parent module
//!   owns the shared contract.

/// Lower one binary expression.
///
/// `a | 0` is JavaScript's integer coercion and is the only bitwise form the
/// vocabulary accepts; any other bitwise operand is refused by name rather
/// than approximated.
pub fn Fn(
	Binary: &ast::BinaryExpression<'_>,

	Scope: &Scope,
) -> Result<Expression, Refusal> {
	match Binary.operator {
		ast::BinaryOperator::BitwiseOR => {
			match match &Binary.right {
				ast::Expression::NumericLiteral(Value) => Value.value == 0.0,

				_ => false,
			} {
				true => {
					Ok(crate::Editor::Project::Expression::Expression::ExpressionExpression::Int32Coerce {
						Value:Box::new(Value_(&Binary.left, Scope)?),
					})
				},

				false => {
					Err(Refusal::New(
						"a bitwise `|` other than `| 0` is outside the P0 \
						 vocabulary: only the integer coercion is modelled",
					))
				},
			}
		},

		ast::BinaryOperator::Addition
		| ast::BinaryOperator::Subtraction
		| ast::BinaryOperator::Multiplication => {
			let Left = Value_(&Binary.left, Scope)?;

			let Right = Value_(&Binary.right, Scope)?;

			let LeftType = Scope.TypeOf(&Left).ok_or_else(|| {
				Refusal::New(
					"the left operand's type is not known here, so its \
					 arithmetic cannot be lowered",
				)
			})?;

			let RightType = Scope.TypeOf(&Right).ok_or_else(|| {
				Refusal::New(
					"the right operand's type is not known here, so its \
					 arithmetic cannot be lowered",
				)
			})?;

			// `+` is concatenation whenever an operand is text, and the check
			// has to happen before the numeric combination: `Combine` refuses
			// a string operand by design.
			if Binary.operator == ast::BinaryOperator::Addition
				&& (LeftType == "String" || RightType == "String")

			{
				return Ok(crate::Editor::Project::Expression::Expression::ExpressionExpression::Concat {
					Left:Box::new(Left),

					Right:Box::new(Right),
				});
			}

			let Operator =
				match (Binary.operator, Combine(&LeftType, &RightType)?) {
					(ast::BinaryOperator::Addition, "U32") => {
						crate::Editor::Project::Expression::Arithmetic::ExpressionArithmetic::SaturatingAdd
					},

					(ast::BinaryOperator::Addition, _) => crate::Editor::Project::Expression::Arithmetic::ExpressionArithmetic::Add,

					(ast::BinaryOperator::Subtraction, "U32") => {
						crate::Editor::Project::Expression::Arithmetic::ExpressionArithmetic::SaturatingSubtract
					},

					(ast::BinaryOperator::Subtraction, _) => {
						crate::Editor::Project::Expression::Arithmetic::ExpressionArithmetic::Subtract
					},

					(..) => crate::Editor::Project::Expression::Arithmetic::ExpressionArithmetic::Multiply,
				};

			Ok(crate::Editor::Project::Expression::Expression::ExpressionExpression::Arithmetic {
				Left:Box::new(Left),

				Operator,

				Right:Box::new(Right),
			})
		},

		ast::BinaryOperator::Division => {
			Err(Refusal::New(
				"`/` is floating-point division in JavaScript; an integer \
				 lowering would silently disagree",
			))
		},

		Other => {
			Ok(crate::Editor::Project::Expression::Expression::ExpressionExpression::Compare {
				Left:Box::new(Value_(&Binary.left, Scope)?),

				Operator:Compare(Other)?,

				Right:Box::new(Value_(&Binary.right, Scope)?),
			})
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
		Expression::Combine::Fn as Combine,
		Operator::Compare::Fn as Compare,
		Statement::Value_::Fn as Value_,
	},
	Project::Expression::{
		Arithmetic::ExpressionArithmetic as Arithmetic,
		Expression::ExpressionExpression as Expression,
	},
};
