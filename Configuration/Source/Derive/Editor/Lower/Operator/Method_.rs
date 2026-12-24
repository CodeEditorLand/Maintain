//! # Derive::Editor::Lower::Operator::Method_: Lower `this.name(..)`.
//!
//! ## Contract
//!
//! - `Fn`: Lower `this.name(..)`.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Operator`; the parent module owns the shared contract.

/// Lower `this.name(..)`.
pub(crate) fn Fn(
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

	Ok(crate::Derive::Editor::Project::Expression::Expression::Enum::Method { Argument, Name:Name.to_string() })
}

use crate::Derive::Editor::Project::Expression::Arithmetic::Enum as Arithmetic;
use crate::Derive::Editor::Project::Expression::Comparison::Enum as Comparison;
use crate::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use crate::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use crate::Derive::Editor::Project::Expression::Intrinsic::Enum as Intrinsic;
use crate::Derive::Editor::Project::Expression::Logic::Enum as Logic;
use crate::Derive::Editor::Project::Model::RecordField::Struct as RecordField;

use crate::Derive::Editor::Lower::Contract::Refusal::Struct as Refusal;

use crate::Derive::Editor::Lower::Contract::Scope::Struct as Scope;

use crate::Derive::Editor::Lower::Expression::Promote::Fn as Promote;
