//! # Derive::Editor::Lower::Operator::Call_: Lower one call: a callback invocation, an intrinsic, a static operation,
//!
//! ## Contract
//!
//! - `Fn`: Lower one call: a callback invocation, an intrinsic, a static
//!   operation,
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Operator`; the parent module owns the
//!   shared contract.

/// Lower one call: a callback invocation, an intrinsic, a static operation,
/// or a method on `this`.
pub(crate) fn Fn(
	Call:&ast::CallExpression<'_>,

	Scope:&Scope,
) -> Result<Expression, Refusal> {

	let Member = match &Call.callee {
		// A parameter holding a callback is invoked, not called: `getLength(f)`
		// names a value, where `Type.operation(..)` names an operation and
		// `this.operation(..)` names the receiver's.
		ast::Expression::Identifier(Identifier)

			if Scope.Parameter.contains_key(Identifier.name.as_str()) =>
		{
			let Callee = Value_(&Call.callee, Scope)?;

			return Ok(crate::Derive::Editor::Project::Expression::Expression::Enum::Invoke {
				Argument:Argument_(Call, Scope)?,

				Callee:Box::new(Callee),
			});
		},

		ast::Expression::StaticMemberExpression(Member) => Member,

		_ => {
			return Err(Refusal::New(
				"a call that is neither `Type.operation(..)`, `Math.max(..)` \
				 nor `this.operation(..)` is outside the P0 vocabulary",
			));
		},
	};

	let Property = Member.property.name.as_str().to_string();

	match &Member.object {
		ast::Expression::Identifier(Identifier) => {
			let Target = Identifier.name.as_str().to_string();

			match Target.as_str() {
				"Math" => Intrinsic_(Call, &Property, Scope),

				_ => {
					let Argument = Argument_(Call, Scope)?;

					let Argument = Promote(
						Argument,

						Scope.Signature.get(&Property),

						Scope,
					);

					match Scope.Operation.contains_key(&Property) {
						true => {
							Ok(crate::Derive::Editor::Project::Expression::Expression::Enum::Call {
								Argument,
								Method:Property,
								Target,
							})
						},

						false => {
							Err(Refusal::New(format!(
								"`{Target}.{Property}` is not an operation \
								 this projection realised"
							)))
						},
					}
				},
			}
		},

		ast::Expression::ThisExpression(_) => {
			let Argument = Argument_(Call, Scope)?;

			Method_(&Property, Argument, Scope)
		},

		_ => {
			Err(Refusal::New(
				"a call on a value other than `this` or a named type is \
				 outside the P0 vocabulary",
			))
		},
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Derive::Editor::{
	Lower::{
		Contract::{Refusal::Struct as Refusal, Scope::Struct as Scope},
		Expression::Promote::Fn as Promote,
		Operator::{
			Argument_::Fn as Argument_,
			Intrinsic_::Fn as Intrinsic_,
			Method_::Fn as Method_,
		},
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
