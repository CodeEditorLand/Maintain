//! # Derive::Editor::Lower::Operator::Argument_: Lower every call argument.
//!
//! ## Contract
//!
//! - `Fn`: Lower every call argument.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Operator`; the parent module owns the
//!   shared contract.

/// Lower every call argument.
pub(crate) fn Fn(
	Call:&ast::CallExpression<'_>,

	Scope:&Scope,
) -> Result<Vec<Expression>, Refusal> {

	let mut Argument = Vec::with_capacity(Call.arguments.len());

	for Each in &Call.arguments {
		Argument.push(Value_(Each.to_expression(), Scope)?);
	}

	Ok(Argument)
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Derive::Editor::{
	Lower::{
		Contract::{Refusal::Struct as Refusal, Scope::Struct as Scope},
		Statement::Value_::Fn as Value_,
	},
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
