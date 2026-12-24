//! # Derive::Editor::Lower::Expression::Binary_: Lower one binary expression.
//!
//! ## Contract
//!
//! - `Fn`: Lower one binary expression.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Expression`; the parent module owns the shared contract.

/// Lower one binary expression.
///
/// `a | 0` is JavaScript's integer coercion and is the only bitwise form the
/// vocabulary accepts; any other bitwise operand is refused by name rather
/// than approximated.
pub(crate) fn Fn(
	Binary:&ast::BinaryExpression<'_>,

	Scope:&Scope,
) -> Result<Expression, Refusal> {
	match Binary.operator {
		ast::BinaryOperator::BitwiseOR => {
			match match &Binary.right {
				ast::Expression::NumericLiteral(Value) => Value.value == 0.0,

				_ => false,
			} {
				true => {
					Ok(crate::Derive::Editor::Project::Expression::Expression::Enum::Int32Coerce {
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
				return Ok(crate::Derive::Editor::Project::Expression::Expression::Enum::Concat {
					Left:Box::new(Left),

					Right:Box::new(Right),
				});
			}

			let Operator =
				match (Binary.operator, Combine(&LeftType, &RightType)?) {
					(ast::BinaryOperator::Addition, "U32") => {
						crate::Derive::Editor::Project::Expression::Arithmetic::Enum::SaturatingAdd
					},

					(ast::BinaryOperator::Addition, _) => crate::Derive::Editor::Project::Expression::Arithmetic::Enum::Add,

					(ast::BinaryOperator::Subtraction, "U32") => {
						crate::Derive::Editor::Project::Expression::Arithmetic::Enum::SaturatingSubtract
					},

					(ast::BinaryOperator::Subtraction, _) => {
						crate::Derive::Editor::Project::Expression::Arithmetic::Enum::Subtract
					},

					(..) => crate::Derive::Editor::Project::Expression::Arithmetic::Enum::Multiply,
				};

			Ok(crate::Derive::Editor::Project::Expression::Expression::Enum::Arithmetic {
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
			Ok(crate::Derive::Editor::Project::Expression::Expression::Enum::Compare {
				Left:Box::new(Value_(&Binary.left, Scope)?),

				Operator:Compare(Other)?,

				Right:Box::new(Value_(&Binary.right, Scope)?),
			})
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

use crate::Derive::Editor::Lower::Contract::Scope::Struct as Scope;

use crate::Derive::Editor::Lower::Expression::Combine::Fn as Combine;

use crate::Derive::Editor::Lower::Statement::Value_::Fn as Value_;

use crate::Derive::Editor::Lower::Operator::Compare::Fn as Compare;
