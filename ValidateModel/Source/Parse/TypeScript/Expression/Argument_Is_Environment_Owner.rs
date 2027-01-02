//! # ValidateModel::Parse::TypeScript::Expression::Argument_Is_Environment_Owner: leaf

/// Whether `Arg` is the build environment: the raw `process.env` expression
/// or the shared generated `ReadEnvironment()` owner (Common's
/// `EnvironmentRegistry` projection), which is the sanctioned build-time
/// environment reader.
pub(in crate::Parse) fn Fn(Arg: &Argument<'_>) -> bool {
	if Argument_Is_Process_Environment(Arg) {
		return true;
	}

	match Arg {
		Argument::CallExpression(Call) => {
			Is_Ident(&Call.callee, "ReadEnvironment")
				&& Call.arguments.is_empty()
		},

		Argument::ParenthesizedExpression(Paren) => {
			Is_Environment_Owner(&Paren.expression)
		},

		_ => false,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Argument,
	CallExpression,
};

use crate::Parse::TypeScript::Expression::Is_Ident::Fn as Is_Ident;
use crate::Parse::TypeScript::Expression::Argument_Is_Process_Environment::Fn as Argument_Is_Process_Environment;
use crate::Parse::TypeScript::Expression::Is_Environment_Owner::Fn as Is_Environment_Owner;
