//! # ValidateModel::Parse::TypeScript::Expression::Argument_Is_Process_Environment: leaf

pub(in crate::Parse) fn Fn(Arg: &Argument<'_>) -> bool {
	match Arg {
		Argument::StaticMemberExpression(Member) => {
			Member.property.name.as_str() == "env"
				&& Ends_With_Process(&Member.object)
		},

		Argument::ParenthesizedExpression(Paren) => {
			Is_Process_Environment(&Paren.expression)
		},

		_ => false,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Argument,
	StaticMemberExpression,
};

use crate::Parse::TypeScript::Expression::Is_Process_Environment::Fn as Is_Process_Environment;
use crate::Parse::TypeScript::Expression::Ends_With_Process::Fn as Ends_With_Process;
