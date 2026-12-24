//! # Derive::Editor::Lower::Operator::Argument_: Lower every call argument.
//!
//! ## Contract
//!
//! - `Fn`: Lower every call argument.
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

use crate::Derive::Editor::Lower::Contract::Scope::Struct as Scope;

use crate::Derive::Editor::Lower::Statement::Value_::Fn as Value_;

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
