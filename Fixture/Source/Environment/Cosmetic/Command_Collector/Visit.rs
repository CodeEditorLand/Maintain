//! # Fixture::Environment::Cosmetic::Command_Collector::Visit: `impl Visit for Struct`
//!
//! ## Contract
//!
//! - `TraitImpl`: `impl Visit for Struct`
//!
//! ## Limits
//!
//! - One leaf of `Fixture::Environment::Cosmetic::Command_Collector`; the
//!   parent module owns the shared contract.

impl<'a> Visit<'a> for CosmeticCommand_Collector<'a> {
	fn visit_variable_declarator(&mut self, It: &VariableDeclarator<'a>) {
		if let BindingPattern::BindingIdentifier(Ident) = &It.id {
			if let Some(Init) = &It.init {
				if let Some(Text) = match Init {
					Expression::StringLiteral(One) => {
						One.value.as_str().map(|Each| Each.to_string())
					},

					Expression::TSAsExpression(One) => {
						match &One.expression {
							Expression::StringLiteral(Lit) => {
								Lit.value.as_str().map(|Each| Each.to_string())
							},

							_ => None,
						}
					},

					_ => None,
				} {
					self.Consts.insert(Ident.name.to_string(), Text.clone());

					let Name = Ident.name.as_str();

					if (Name.contains("COMMAND_ID") || Name.ends_with("_ID"))
						&& self.Looks(&Text)
					{
						self.Push(&Text, It.span.start);
					}
				}
			}
		}

		walk::walk_variable_declarator(self, It);
	}

	fn visit_object_property(&mut self, It: &ObjectProperty<'a>) {
		let Key = match &It.key {
			PropertyKey::StaticIdentifier(One) => Some(One.name.as_str()),

			_ => None,
		};

		if Key == Some("id") {
			let Text = match &It.value {
				Expression::StringLiteral(One) => {
					One.value.as_str().map(|Each| Each.to_string())
				},

				Expression::Identifier(One) => {
					self.Consts.get(One.name.as_str()).cloned()
				},

				_ => None,
			};

			if let Some(Text) = Text {
				if self.Looks(&Text) {
					self.Push(&Text, It.span.start);
				}
			}
		}

		walk::walk_object_property(self, It);
	}

	fn visit_property_definition(&mut self, It: &PropertyDefinition<'a>) {
		let Key = match &It.key {
			PropertyKey::StaticIdentifier(One) => Some(One.name.as_str()),

			_ => None,
		};

		if Key == Some("ID") {
			if let Some(Value) = &It.value {
				if let Some(Text) = match Value {
					Expression::StringLiteral(One) => {
						One.value.as_str().map(|Each| Each.to_string())
					},

					_ => None,
				} {
					if self.Looks(&Text) {
						self.Push(&Text, It.span.start);
					}
				}
			}
		}

		walk::walk_property_definition(self, It);
	}

	fn visit_new_expression(&mut self, It: &NewExpression<'a>) {
		if let Expression::Identifier(Callee) = &It.callee {
			if Callee.name == "ApiCommand" {
				for Each in It.arguments.iter().take(2) {
					if let Argument::StringLiteral(One) = Each {
						if let Some(Text) = One.value.as_str() {
							if self.Looks(Text)
								|| Text.starts_with('_')
								|| Text == "setContext"
							{
								self.Push(Text, It.span.start);
							}
						}
					}
				}
			}
		}

		walk::walk_new_expression(self, It);
	}

	fn visit_call_expression(&mut self, It: &CallExpression<'a>) {
		if self.Is_Register(&It.callee) {
			if let Some(First) = It.arguments.first() {
				let ID = match First {
					Argument::StringLiteral(One) => {
						One.value.as_str().map(|Each| Each.to_string())
					},

					Argument::Identifier(One) => {
						self.Consts.get(One.name.as_str()).cloned()
					},

					_ => None,
				};

				if let Some(ID) = ID {
					self.Push(&ID, It.span.start);
				}
			}
		}

		walk::walk_call_expression(self, It);
	}
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		Argument,
		BindingPattern,
		CallExpression,
		Expression,
		NewExpression,
		ObjectProperty,
		PropertyDefinition,
		PropertyKey,
		VariableDeclarator,
	},
	Traverse::{Visit, walk},
};

use super::CosmeticCommand_Collector;
