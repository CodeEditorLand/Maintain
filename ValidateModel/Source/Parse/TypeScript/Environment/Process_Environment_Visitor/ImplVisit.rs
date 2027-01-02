//! # ValidateModel::Parse::TypeScript::Environment::Process_Environment_Visitor::ImplVisit: leaf

impl<'a> Visit<'a> for super::Struct {
	fn visit_static_member_expression(
		&mut self,

		It: &StaticMemberExpression<'a>,
	) {
		if It.property.name.as_str() == "env" && Ends_With_Process(&It.object) {
			self.Offsets.push(It.span.start as usize);
		}

		walk::walk_static_member_expression(self, It);
	}
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		StaticMemberExpression,
	},
	Traverse::{Visit, walk},
};

use crate::Parse::TypeScript::Expression::Ends_With_Process::Fn as Ends_With_Process;
