//! # ValidateModel::Parse::TypeScript::Environment::Environment_Visitor::ImplVisit: leaf

impl<'a> Visit<'a> for super::Struct {
	fn visit_static_member_expression(
		&mut self,

		It: &StaticMemberExpression<'a>,
	) {
		if It.property.name.as_str() == "env"
			&& matches!(&It.object, Expression::ImportMeta(_))
		{
			self.Bases.push(It.span.start as usize);
		}

		if let Some(Start) = Environment_Base_Start(&It.object) {
			self.Dots.push((Start, It.property.name.to_string()));
		}

		walk::walk_static_member_expression(self, It);
	}

	fn visit_computed_member_expression(
		&mut self,

		It: &ComputedMemberExpression<'a>,
	) {
		if let Some(Start) = Environment_Base_Start(&It.object) {
			self.Brackets.push((
				Start,
				match &It.expression {
					Expression::StringLiteral(Text) => {
						Text.value.as_str().map(str::to_string)
					},

					_ => None,
				},
			));
		}

		walk::walk_computed_member_expression(self, It);
	}
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		ComputedMemberExpression,
		Expression,
		StaticMemberExpression,
	},
	Traverse::{Visit, walk},
};

use crate::Parse::TypeScript::Environment::Environment_Base_Start::Fn as Environment_Base_Start;
