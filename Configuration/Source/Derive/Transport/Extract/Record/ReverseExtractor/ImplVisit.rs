//! # Derive::Transport::Extract::Record::ReverseExtractor::ImplVisit: `Parse::Visit::Trait<Vec<Reverse>> for ReverseExtractor` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit::Trait<Vec<Reverse>> for ReverseExtractor``: reads the
//!   `ReverseRoutes` array of `Generated/ReverseRoutes.ts` into reverse rows.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Extract::Record::ReverseExtractor`; the
//!   parent module owns the shared contract.

impl crate::Derive::Editor::Parse::Visit::Trait<Vec<Reverse>> for Struct {
	fn Fn(
		&self,

		Program:&ast::Program<'_>,
	) -> Result<Vec<Reverse>, Vec<String>> {
		for Statement in &Program.body {
			let Declaration = match Statement {
				ast::Statement::VariableDeclaration(Value) => Some(Value),

				ast::Statement::ExportDeclaration(Export) => {
					match &Export.declaration {
						ast::Declaration::VariableDeclaration(Value) => {
							Some(Value)
						},

						_ => None,
					}
				},

				_ => None,
			};

			let Some(Declaration) = Declaration else {
				continue;
			};

			for Declarator in &Declaration.declarations {
				let Name = match &Declarator.id {
					ast::BindingPattern::BindingIdentifier(Identifier) => {
						Identifier.name.as_str()
					},

					_ => continue,
				};

				if Name != "ReverseRoutes" {
					continue;
				}

				let Some(mut Init) = Declarator.init.as_ref() else {
					continue;
				};

				loop {
					Init = match Init {
						ast::Expression::TSAsExpression(One) => {
							&One.expression
						},

						ast::Expression::TSSatisfiesExpression(One) => {
							&One.expression
						},

						ast::Expression::ParenthesizedExpression(One) => {
							&One.expression
						},

						_ => break,
					};
				}

				let ast::Expression::ArrayExpression(Array) = Init else {
					continue;
				};

				let mut Rows:Vec<Reverse> = Vec::new();

				for Element in &Array.elements {
					let ast::ArrayExpressionElement::ObjectExpression(Object) =
						Element
					else {
						continue;
					};

					let mut Values:BTreeMap<String, String> = BTreeMap::new();

					for Property in &Object.properties {
						let ast::ObjectPropertyKind::ObjectProperty(Property) =
							Property
						else {
							continue;
						};

						let Key = match &Property.key {
							ast::PropertyKey::StaticIdentifier(Identifier) => {
								Identifier.name.as_str()
							},

							ast::PropertyKey::StaticStringLiteral(Text) => {
								Text.value.as_str().unwrap_or("")
							},

							ast::PropertyKey::StringLiteral(Text) => {
								Text.value.as_str().unwrap_or("")
							},

							_ => continue,
						};

						if let ast::Expression::StringLiteral(Text) =
							&Property.value
						{
							if let Some(Value) = Text.value.as_str() {
								Values
									.insert(Key.to_string(), Value.to_string());
							}
						}
					}

					let Get = |Name:&str| -> Result<String, Vec<String>> {
						Values.get(Name).cloned().ok_or_else(|| {
							vec![format!(
								"{ReversePath}: a `ReverseRoutes` row has no \
								 string `{Name}`"
							)]
						})
					};

					Rows.push(Reverse {
						Key:Get("Key")?,

						Kind:Get("Kind")?,

						Shape:Get("Shape")?,

						Proxy:Get("Proxy")?,

						Family:Get("Family")?,

						HandlerId:Get("HandlerId")?,

						Source:Get("Source")?,
					});
				}

				return Ok(Rows);
			}
		}

		Err(vec![format!("{ReversePath}: no `ReverseRoutes` array")])
	}
}

use std::collections::BTreeMap;

use oxc_ast::ast;

use crate::Derive::Transport::Extract::Path::Reverse::Const as ReversePath;
use crate::Derive::Transport::Extract::Record::Reverse::Struct as Reverse;
use crate::Derive::Transport::Extract::Record::ReverseExtractor::Struct;
