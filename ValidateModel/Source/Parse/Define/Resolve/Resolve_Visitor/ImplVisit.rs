//! # ValidateModel::Parse::Define::Resolve::Resolve_Visitor::ImplVisit: leaf

impl<'a> Visit<'a> for super::Struct {
	fn visit_computed_member_expression(
		&mut self,

		It: &ComputedMemberExpression<'a>,
	) {
		if Is_Ident(&It.object, "Env") {
			if let Expression::StringLiteral(Key) = &It.expression {
				if Key.value.as_str() == Some("__LAND_DEFINES__") {
					self.Flags.Environment_Land_Defines = true;
				}
			}
		}

		walk::walk_computed_member_expression(self, It);
	}

	fn visit_for_of_statement(&mut self, It: &ForOfStatement<'a>) {
		if Is_Ident(&It.right, "DefineTable") {
			self.Flags.Iterates_Table = true;
		}

		walk::walk_for_of_statement(self, It);
	}

	fn visit_call_expression(&mut self, It: &CallExpression<'a>) {
		if Is_Ident(&It.callee, "DecodeBoundaryJSON") {
			if let Some(Argument::Identifier(Ident)) = It.arguments.first() {
				if Ident.name.as_str() == "Raw" {
					self.Flags.Decode_Boundary_Raw = true;
				}
			}
		}

		walk::walk_call_expression(self, It);
	}

	fn visit_assignment_expression(
		&mut self,

		It: &Syntactic::TypeScript::Oxc::Ast::ast::AssignmentExpression<'a>,
	) {
		if let AssignmentTarget::ComputedMemberExpression(Left) = &It.left {
			if Is_Ident(&Left.object, "Out")
				&& Is_Out_Row_Define(&Left.expression)
			{
				match &It.right {
					Expression::CallExpression(Call) => {
						if Is_Ident(&Call.callee, "String") {
							if matches!(Call.arguments.first(), Some(Argument::Identifier(Ident)) if Ident.name.as_str() == "Dev")
							{
								self.Flags.Dev_Bare = true;
							}
						}

						if Is_Member(&Call.callee, "JSON", "stringify") {
							match Call.arguments.first() {
								Some(Argument::Identifier(Ident))
									if Ident.name.as_str() == "Increment" =>
								{
									self.Flags.Increment_JSON = true;
								},

								Some(Argument::LogicalExpression(Logical)) => {
									if Logical.operator
										== LogicalOperator::Coalesce
										&& matches!(&Logical.left, Expression::ComputedMemberExpression(Environment) if Is_Ident(&Environment.object, "Env") && Is_Row_Member(&Environment.expression, "Env"))
										&& Is_Row_Member(
											&Logical.right,
											"Default",
										) {
										self.Flags.Environment_JSON = true;
									}
								},

								_ => {},
							}
						}
					},

					_ => {},
				}
			}
		}

		walk::walk_assignment_expression(self, It);
	}
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		Argument,
		AssignmentTarget,
		CallExpression,
		ComputedMemberExpression,
		Expression,
		ForOfStatement,
		LogicalOperator,
	},
	Traverse::{Visit, walk},
};

use crate::Parse::TypeScript::Expression::Is_Ident::Fn as Is_Ident;
use crate::Parse::TypeScript::Expression::Is_Member::Fn as Is_Member;
use crate::Parse::Define::Resolve::Is_Out_Row_Define::Fn as Is_Out_Row_Define;
use crate::Parse::Define::Resolve::Is_Row_Member::Fn as Is_Row_Member;
