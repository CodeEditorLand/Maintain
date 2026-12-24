//! # Derive::Editor::Lower::Operator::Intrinsic_: Lower one qualified intrinsic: `Math.max` or `Math.min`.
//!
//! ## Contract
//!
//! - `Fn`: Lower one qualified intrinsic: `Math.max` or `Math.min`.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Operator`; the parent module owns the shared contract.

/// Lower one qualified intrinsic: `Math.max` or `Math.min`.
pub(crate) fn Fn(
	Call:&ast::CallExpression<'_>,

	Method:&str,

	Scope:&Scope,
) -> Result<Expression, Refusal> {
	let Intrinsic = match Method {
		"max" => crate::Derive::Editor::Project::Expression::Intrinsic::Enum::Max,

		"min" => crate::Derive::Editor::Project::Expression::Intrinsic::Enum::Min,

		Other => {
			return Err(Refusal::New(format!(
				"`Math.{Other}(..)` is outside the P0 vocabulary: only \
				 `Math.max` is modelled"
			)));
		},
	};

	let Argument = Argument_(Call, Scope)?;

	match Argument.len() == 2 {
		true => Ok(crate::Derive::Editor::Project::Expression::Expression::Enum::Intrinsic { Argument, Intrinsic }),

		false => {
			Err(Refusal::New(format!(
				"`Math.max(..)` takes two arguments in this vocabulary, not {}",
				Argument.len()
			)))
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

use crate::Derive::Editor::Lower::Operator::Argument_::Fn as Argument_;
