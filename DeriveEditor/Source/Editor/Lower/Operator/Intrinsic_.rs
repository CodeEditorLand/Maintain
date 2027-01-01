//! # DeriveEditor::Editor::Lower::Operator::Intrinsic_: Lower one qualified intrinsic: `Math.max` or `Math.min`.
//!
//! ## Contract
//!
//! - `Fn`: Lower one qualified intrinsic: `Math.max` or `Math.min`.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Operator`; the parent module
//!   owns the shared contract.

/// Lower one qualified intrinsic: `Math.max` or `Math.min`.
pub fn Fn(
	Call: &ast::CallExpression<'_>,

	Method: &str,

	Scope: &Scope,
) -> Result<Expression, Refusal> {
	let Intrinsic = match Method {
		"max" => crate::Editor::Project::Expression::Intrinsic::ExpressionIntrinsic::Max,

		"min" => crate::Editor::Project::Expression::Intrinsic::ExpressionIntrinsic::Min,

		Other => {
			return Err(Refusal::New(format!(
				"`Math.{Other}(..)` is outside the P0 vocabulary: only \
				 `Math.max` is modelled"
			)));
		},
	};

	let Argument = Argument_(Call, Scope)?;

	match Argument.len() == 2 {
		true => Ok(
			crate::Editor::Project::Expression::Expression::ExpressionExpression::Intrinsic {
				Argument,
				Intrinsic,
			},
		),

		false => {
			Err(Refusal::New(format!(
				"`Math.max(..)` takes two arguments in this vocabulary, not {}",

				Argument.len()
			)))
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
		Operator::Argument_::Fn as Argument_,
	},
	Project::Expression::{
		Expression::ExpressionExpression as Expression,
		Intrinsic::ExpressionIntrinsic as Intrinsic,
	},
};
