//! # DeriveEditor::Editor::Lower::Operator::Method_: Lower `this.name(..)`.
//!
//! ## Contract
//!
//! - `Fn`: Lower `this.name(..)`.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Operator`; the parent module owns the
//!   shared contract.

/// Lower `this.name(..)`.
pub fn Fn(
	Name:&str,

	Argument:Vec<Expression>,

	Scope:&Scope,
) -> Result<Expression, Refusal> {

	let Argument = Promote(Argument, Scope.Signature.get(Name), Scope);

	match Scope.Operation.contains_key(Name) {
		true => {},

		false => {
			return Err(Refusal::New(format!(
				"`this.{Name}(..)` is not an operation this projection \
				 realised"
			)));
		},
	}

	match Scope.Signature.get(Name) {
		Some(Expected) if Expected.len() == Argument.len() => {},

		Some(Expected) => {
			return Err(Refusal::New(format!(
				"`this.{Name}(..)` passes {} arguments but the projection \
				 declares {}: a partial default call is not representable",
				Argument.len(),

				Expected.len()
			)));
		},

		None => {
			return Err(Refusal::New(format!(
				"`this.{Name}(..)` has no declared arity in this projection"
			)));
		},
	}

	Ok(crate::Editor::Project::Expression::Expression::ExpressionExpression::Method {
		Argument,
		Name:Name.to_string(),
	})
}

use crate::Editor::{
	Lower::{
		Contract::{
			Refusal::ContractRefusal as Refusal,
			Scope::ContractScopeRow as Scope,
		},
		Expression::Promote::Fn as Promote,
	},
	Project::Expression::Expression::ExpressionExpression,
};

use crate::Editor::Project::Expression::Expression::ExpressionExpression as Expression;
