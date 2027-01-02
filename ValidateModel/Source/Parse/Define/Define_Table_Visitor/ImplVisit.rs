//! # ValidateModel::Parse::Define::Define_Table_Visitor::ImplVisit: leaf

impl<'a> Visit<'a> for super::Struct {
	fn visit_variable_declarator(&mut self, It: &VariableDeclarator<'a>) {
		if let BindingPattern::BindingIdentifier(Ident) = &It.id {
			if Ident.name.as_str() == "DefineTable" {
				if let Some(Expression::ArrayExpression(Array)) = &It.init {
					self.Found = true;

					for Element in &Array.elements {
						let Object = match Element {
							ArrayExpressionElement::ObjectExpression(
								Object,
							) => Object,

							_ => continue,
						};

						let mut Define: Option<String> = None;

						let mut Environment: Option<String> = None;

						let mut Default: Option<String> = None;

						let mut Kind: Option<String> = None;

						for Property in &Object.properties {
							let ObjectPropertyKind::ObjectProperty(Property) =
								Property
							else {
								continue;
							};

							let Key = match &Property.key {
								PropertyKey::StaticIdentifier(Key) => {
									Key.name.as_str()
								},

								PropertyKey::StaticStringLiteral(Key) => {
									Key.value.as_str().unwrap_or("")
								},

								_ => continue,
							};

							let Value = match &Property.value {
								Expression::StringLiteral(Value) => {
									Value.value.as_str().map(str::to_string)
								},

								_ => None,
							};

							match Key {
								"Define" => Define = Value,

								"Env" => Environment = Value,

								"Default" => Default = Value,

								"Kind" => Kind = Value,

								_ => {},
							}
						}

						if let (
							Some(Define),
							Some(Environment),
							Some(Default),
							Some(Kind),
						) = (Define, Environment, Default, Kind)
						{
							self.Rows.push(Define_Row {
								Define,
								Environment,
								Default,
								Kind,
							});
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
		ArrayExpressionElement,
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

use crate::Parse::Define::Define_Row::Struct as Define_Row;
