//! # LibraryMaintain::Fixture::Environment::Command_Collector: collects command ids and their lines from one parsed module
//!
//! ## Contract
//!
//! - `Command_Collector`: visitor that records dotted command ids and their
//!   1-based line numbers from one parsed module; `Extract` constructs it.
//!
//! ## Limits
//!
//! - Recognises `registerCommand`, `ApiCommand`, `*_ID`/`*COMMAND_ID`
//!   declarations and `id`/`ID` properties; other command shapes are ignored.

use bbtree::unsync::BBTreeMap;

use oxc_ast::ast::{
	Argument,
	BindingPattern,
	CallExpression,
	Expression,
	NewExpression,
	ObjectProperty,
	PropertyDefinition,
	PropertyKey,
	VariableDeclarator,
};

use oxc_ast_visit::{Visit, walk};

/// Collects command ids and their lines from one parsed module.
pub struct Command_Collector<'a> {

	pub Text:&'a str,

	pub Rows:Vec<(String, Option<u32>)>,

	pub Consts:BBTreeMap<String, String>,
}

impl<'a> Command_Collector<'a> {

	/// Whether a callee is `registerCommand` (bare or member).
	fn Is_Register(&self, Callee:&Expression<'a>) -> bool {
		match Callee {
			Expression::Identifier(One) => One.name == "registerCommand",

			Expression::StaticMemberExpression(One) => {
				One.property.name == "registerCommand"
			},

			_ => false,
		}
	}

	/// Whether an id looks like a dotted command id with no spaces.
	fn Looks(&self, ID:&str) -> bool { ID.contains('.') && !ID.contains(' ') }

	/// Record one command row at the 1-based line of `Start`.
	fn Push(&mut self, ID:&str, Start:u32) {
		let At = (Start as usize).min(self.Text.len());

		let Line = self.Text[..At].bytes().filter(|Each| *Each == b'\n').count()

			as u32
			+ 1;

		self.Rows.push((ID.to_string(), Some(Line)));
	}
}

impl<'a> Visit<'a> for Command_Collector<'a> {

	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		if let BindingPattern::BindingIdentifier(Ident) = &It.id {
			if let Some(Init) = &It.init {
				let Text = match Init {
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
				};

				if let Some(Text) = Text {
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

	fn visit_object_property(&mut self, It:&ObjectProperty<'a>) {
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

	fn visit_property_definition(&mut self, It:&PropertyDefinition<'a>) {
		let Key = match &It.key {
			PropertyKey::StaticIdentifier(One) => Some(One.name.as_str()),

			_ => None,
		};

		if Key == Some("ID") {
			if let Some(Value) = &It.value {
				let Text = match Value {
					Expression::StringLiteral(One) => {
						One.value.as_str().map(|Each| Each.to_string())
					},

					_ => None,
				};

				if let Some(Text) = Text {
					if self.Looks(&Text) {
						self.Push(&Text, It.span.start);
					}
				}
			}
		}

		walk::walk_property_definition(self, It);
	}

	fn visit_new_expression(&mut self, It:&NewExpression<'a>) {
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

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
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
