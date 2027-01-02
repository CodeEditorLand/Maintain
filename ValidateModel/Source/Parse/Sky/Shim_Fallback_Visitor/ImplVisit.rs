//! # ValidateModel::Parse::Sky::Shim_Fallback_Visitor::ImplVisit: leaf

impl<'a> Visit<'a> for super::Struct {
	fn visit_logical_expression(
		&mut self,

		It: &Syntactic::TypeScript::Oxc::Ast::ast::LogicalExpression<'a>,
	) {
		if It.operator == LogicalOperator::Coalesce {
			if (match &It.left {
				Expression::ComputedMemberExpression(Computed) => {
					(Is_Ident(&Computed.object, "BakedRoute")
						|| Is_Member(&Computed.object, "BakedRoute", "Tiers"))
						&& matches!(&Computed.expression, Expression::StringLiteral(Key) if Key.value.as_str() == Some("Shim"))
				},

				_ => false,
			}) || match &It.left {
				Expression::ComputedMemberExpression(Computed) => {
					Is_Member(&Computed.object, "BakedRoute", "Tiers")
						&& matches!(&Computed.expression, Expression::StringLiteral(Key) if Key.value.as_str() == Some("Shim"))
				},

				_ => false,
			} && matches!(&It.right, Expression::StringLiteral(Text) if Text.value.as_str() == Some("None"))
			{
				self.Found = true;
			}
		}

		walk::walk_logical_expression(self, It);
	}
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		ComputedMemberExpression,
		Expression,
		LogicalOperator,
	},
	Traverse::{Visit, walk},
};

use crate::Parse::TypeScript::Expression::Is_Ident::Fn as Is_Ident;
use crate::Parse::TypeScript::Expression::Is_Member::Fn as Is_Member;
