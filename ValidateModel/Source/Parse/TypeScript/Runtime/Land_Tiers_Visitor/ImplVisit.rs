//! # ValidateModel::Parse::TypeScript::Runtime::Land_Tiers_Visitor::ImplVisit: leaf

impl<'a> Visit<'a> for super::Struct {
	fn visit_static_member_expression(
		&mut self,

		It: &StaticMemberExpression<'a>,
	) {
		if It.property.name.as_str() == "__LandTiers" {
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
