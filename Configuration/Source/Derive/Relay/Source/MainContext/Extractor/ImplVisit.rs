//! # Derive::Relay::Source::MainContext::Extractor::ImplVisit: `Parse::Visit<Struct> for Extractor<'_>` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit<Struct> for Extractor<'_>``: `Parse::Visit<Struct> for Extractor<'_>` implementation
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Source::MainContext::Extractor`; the parent module owns the shared contract.

impl crate::Derive::Editor::Parse::Visit::Trait<Struct> for Extractor<'_> {
	fn Fn(&self, Program:&ast::Program<'_>) -> Result<Struct, Vec<String>> {
		let mut MethodRows:Option<&ast::ArrayExpression<'_>> = None;

		let mut ShapeRows:Option<&ast::ArrayExpression<'_>> = None;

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

				if Name != "MAIN_CONTEXT_METHODS" {
					if Name == "MAIN_CONTEXT_ROWS" {
						if let Some(Init) = &Declarator.init {
							if let ast::Expression::ArrayExpression(Array) =
								Unwrap(Init)
							{
								ShapeRows = Some(Array);
							}
						}
					}

					continue;
				}

				if let Some(Init) = &Declarator.init {
					if let ast::Expression::ArrayExpression(Array) =
						Unwrap(Init)
					{
						MethodRows = Some(Array);
					}
				}
			}
		}

		let Some(MethodRows) = MethodRows else {
			return Err(vec![format!(
				"{}: no `MAIN_CONTEXT_METHODS` array",
				self.Path
			)]);
		};

		let Some(ShapeRows) = ShapeRows else {
			return Err(vec![format!(
				"{}: no `MAIN_CONTEXT_ROWS` array",
				self.Path
			)]);
		};

		let mut Shapes:BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

		for Element in &ShapeRows.elements {
			let ast::ArrayExpressionElement::ObjectExpression(Object) =
				Element
			else {
				continue;
			};

			if let Some(Shape) = ObjectString(Object, "Shape") {
				Shapes.entry(Shape).or_default();
			}
		}

		let mut Methods = 0usize;

		for Element in &MethodRows.elements {
			let ast::ArrayExpressionElement::ObjectExpression(Object) =
				Element
			else {
				continue;
			};

			let Shape = ObjectString(Object, "Shape");

			let Method = ObjectString(Object, "Method");

			match (Shape, Method) {
				(Some(Shape), Some(Method)) => {
					Shapes.entry(Shape).or_default().insert(Method);

					Methods += 1;
				},

				_ => {
					return Err(vec![format!(
						"{}: a `MAIN_CONTEXT_METHODS` row has no \
						 string `Shape`/`Method`",
						self.Path
					)]);
				},
			}
		}

		Ok(Struct { Methods, Shapes })
	}
}

use oxc_ast::ast;

use std::collections::{BTreeMap, BTreeSet};


use crate::Derive::Editor::Parse;

use crate::Derive::Relay::Record::Unwrap::Fn as Unwrap;

use crate::Derive::Relay::Source::MainContext::Struct;

use crate::Derive::Relay::Source::MainContext::Extractor::Struct as Extractor;


use crate::Derive::Relay::Source::MainContext::ObjectString::Fn as ObjectString;
