//! # ValidateModel::Parse::Sky::Baked_Visitor::ImplVisit: leaf

impl<'a> Visit<'a> for super::Struct {
	fn visit_variable_declarator(&mut self, It: &VariableDeclarator<'a>) {
		if let BindingPattern::BindingIdentifier(Ident) = &It.id {
			match Ident.name.as_str() {
				"BakedRoute" => {
					if let Some(Expression::CallExpression(Call)) = &It.init {
						if Is_Ident(&Call.callee, "ResolveRoute")
							&& Call
								.arguments
								.first()
								.is_some_and(Argument_Is_Environment_Owner)
						{
							self.Flags.Baked_Route = true;
						}
					}
				},

				"BakedTierShim" => {
					if let Some(Init) = &It.init {
						let mut Finder = Shim_Fallback_Visitor { Found: false };

						Finder.visit_expression(Init);

						if Finder.Found {
							self.Flags.Tier_Shim_Fallback = true;
						}
					}
				},

				_ => {},
			}
		}

		walk::walk_variable_declarator(self, It);
	}
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		BindingPattern,
		CallExpression,
		Expression,
		VariableDeclarator,
	},
	Traverse::{Visit, walk},
};

use crate::Parse::TypeScript::Expression::Is_Ident::Fn as Is_Ident;
use crate::Parse::TypeScript::Expression::Argument_Is_Environment_Owner::Fn as Argument_Is_Environment_Owner;
use crate::Parse::Sky::Shim_Fallback_Visitor::Struct as Shim_Fallback_Visitor;
