//! # ValidateModel::Parse::TypeScript::Tier::Channel_Route_Visitor::ImplVisit: leaf

impl<'a> Visit<'a> for super::Struct {
	fn visit_variable_declarator(&mut self, It: &VariableDeclarator<'a>) {
		if let BindingPattern::BindingIdentifier(Ident) = &It.id {
			if Ident.name.as_str().starts_with("ChannelRouteTier") {
				if let Some(Expression::ObjectExpression(Object)) = &It.init {
					for Property in &Object.properties {
						let ObjectPropertyKind::ObjectProperty(Property) =
							Property
						else {
							continue;
						};

						let Key = match &Property.key {
							PropertyKey::StaticIdentifier(Key) => {
								Some(Key.name.to_string())
							},

							PropertyKey::StaticStringLiteral(Key) => {
								Key.value.as_str().map(str::to_string)
							},

							_ => None,
						};

						if let (Some(Key), Some(Value)) = (
							Key,
							match &Property.value {
								Expression::StringLiteral(Text) => {
									Text.value.as_str().map(str::to_string)
								},

								_ => None,
							},
						) {
							self.Routes.insert(Key, Value);
						}
					}
				}
			}
		}

		walk::walk_variable_declarator(self, It);
	}
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		BindingPattern,
		Expression,
		ObjectExpression,
		ObjectProperty,
		ObjectPropertyKind,
		PropertyKey,
		VariableDeclarator,
	},
	Traverse::{Visit, walk},
};
