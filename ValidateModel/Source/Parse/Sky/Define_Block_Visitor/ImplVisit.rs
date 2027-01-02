//! # ValidateModel::Parse::Sky::Define_Block_Visitor::ImplVisit: leaf

impl<'a> Visit<'a> for super::Struct {
	fn visit_object_property(&mut self, It: &ObjectProperty<'a>) {
		let Key = match &It.key {
			PropertyKey::StaticIdentifier(Key) => Some(Key.name.as_str()),

			PropertyKey::StaticStringLiteral(Key) => Key.value.as_str(),

			_ => None,
		};

		match Key {
			Some("__LAND_ROUTE__")
				if Is_JSON_Stringify(&It.value, "BakedRoute") =>
			{
				self.Flags.Land_Route = true;
			},

			Some("__LandTier_Shim__")
				if Is_JSON_Stringify(&It.value, "BakedTierShim") =>
			{
				self.Flags.Land_Tier_Shim = true;
			},

			_ => {},
		}

		walk::walk_object_property(self, It);
	}

	fn visit_spread_element(&mut self, It: &SpreadElement<'a>) {
		if let Expression::CallExpression(Call) = &It.argument {
			if Is_Ident(&Call.callee, "ResolveDefines") {
				if Call
					.arguments
					.first()
					.is_some_and(Argument_Is_Environment_Owner)
				{
					self.Flags.Spreads_Resolve = true;
				}
			}
		}

		walk::walk_spread_element(self, It);
	}

	fn visit_call_expression(&mut self, It: &CallExpression<'a>) {
		if Is_Member(&It.callee, "Object", "entries") {
			if let Some(Argument::StaticMemberExpression(Member)) =
				It.arguments.first()
			{
				if Is_Ident(&Member.object, "BakedRoute")
					&& Member.property.name.as_str() == "Tiers"
				{
					self.Flags.Tier_Entries = true;
				}
			}
		}

		walk::walk_call_expression(self, It);
	}

	fn visit_template_literal(&mut self, It: &TemplateLiteral<'a>) {
		if It.quasis.first().map(|Each| Each.value.raw.as_str()).unwrap_or("")
			== "import.meta.env.Tier"
		{
			if let Some(Expression::Identifier(Ident)) = It.expressions.first()
			{
				if Ident.name.as_str() == "Capability" {
					self.Flags.Tier_Template = true;
				}
			}
		}

		walk::walk_template_literal(self, It);
	}
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		Argument,
		CallExpression,
		Expression,
		ObjectProperty,
		PropertyKey,
		SpreadElement,
		StaticMemberExpression,
		TemplateLiteral,
	},
	Traverse::{Visit, walk},
};

use crate::Parse::TypeScript::Expression::Is_Ident::Fn as Is_Ident;
use crate::Parse::TypeScript::Expression::Is_Member::Fn as Is_Member;
use crate::Parse::TypeScript::Expression::Is_JSON_Stringify::Fn as Is_JSON_Stringify;
use crate::Parse::TypeScript::Expression::Argument_Is_Environment_Owner::Fn as Argument_Is_Environment_Owner;
