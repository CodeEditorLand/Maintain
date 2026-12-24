//! # Derive::IPC::Extract::Extractor::ImplVisit: `Parse::Visit<Operation> for Extractor<'_>` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit<Operation> for Extractor<'_>``: `Parse::Visit<Operation> for Extractor<'_>` implementation
//!
//! ## Limits
//!
//! - One leaf of `Derive::IPC::Extract::Extractor`; the parent module owns the shared contract.

impl crate::Derive::Editor::Parse::Visit::Trait<Operation> for Struct<'_> {
	fn Fn(&self, Program:&ast::Program<'_>) -> Result<Operation, Vec<String>> {
		let mut Channel:Option<String> = None;

		let mut Body:Option<&ast::ClassBody<'_>> = None;

		for Each in &Program.body {
			match Each {
				ast::Statement::VariableDeclaration(Declaration) => {
					match Constant(Declaration, self.Constant)? {
						Some(Each) => Channel = Some(Each),

						None => {},
					}
				},

				ast::Statement::ClassDeclaration(Declaration) => {
					match Named(&Declaration.id, self.Class) {
						true => Body = Some(&Declaration.body),

						false => {},
					}
				},

				ast::Statement::ExportDeclaration(Export) => {
					match &Export.declaration {
						ast::Declaration::ClassDeclaration(Declaration) => {
							match Named(&Declaration.id, self.Class) {
								true => Body = Some(&Declaration.body),

								false => {},
							}
						},

						ast::Declaration::VariableDeclaration(Declaration) => {
							match Constant(Declaration, self.Constant)? {
								Some(Each) => Channel = Some(Each),

								None => {},
							}
						},

						_ => {},
					}
				},

				_ => {},
			}
		}

		let Channel = M!(Take_Some_Or(Channel, Each, {
			return Err(vec![format!(
				"no string constant named `{}` in the selected module",
				self.Constant
			)]);
		}));

		let Body = M!(Take_Some_Or(Body, Each, {
			return Err(vec![format!(
				"no class named `{}` in the selected module",
				self.Class
			)]);
		}));

		let mut Found:Option<&ast::MethodDefinition<'_>> = None;

		for Each in &Body.body {
			match Each {
				ast::ClassElement::MethodDefinition(Method) => {
					let Name = match &Method.key {
						ast::PropertyKey::StaticIdentifier(Identifier) => {
							Identifier.name.as_str()
						},

						_ => continue,
					};

					match Name == self.Method {
						true => Found = Some(Method),

						false => {},
					}
				},

				_ => {},
			}
		}

		let Method = M!(Take_Some_Or(Found, Each, {
			return Err(vec![format!(
				"no method named `{}` on class `{}`",
				self.Method, self.Class
			)]);
		}));

		let mut Parameter:Vec<Parameter> = Vec::new();

		let mut ExplicitToken = false;

		for (Index, Each) in Method.value.params.items.iter().enumerate() {
			let Name = match &Each.pattern {
				ast::BindingPattern::BindingIdentifier(Identifier) => {
					Identifier.name.as_str().to_string()
				},

				_ => {
					return Err(vec![
						"a parameter without a binding identifier is outside \
						 the vocabulary"
							.to_string(),
					]);
				},
			};

			let Type = match Each.type_annotation.as_deref() {
				Some(Annotation) => {
					Slice(self.Text, Annotation.type_annotation.span())
				},

				None => {
					return Err(vec![format!(
						"parameter `{Name}` has no type annotation"
					)]);
				},
			};

			match Type.contains("CancellationToken") {
				true => ExplicitToken = true,

				false => {},
			}

			Parameter.push(Parameter {
				Index:Index as u32,

				Required:!Each.optional,

				Type,
			});
		}

		let ResultType = match Method.value.return_type.as_deref() {
			Some(Annotation) => {
				Slice(self.Text, Annotation.type_annotation.span())
			},

			None => {
				return Err(vec![format!(
					"method `{}` has no return type annotation",
					self.Method
				)]);
			},
		};

		let Asynchronous = ResultType.starts_with("Promise");

		Ok(Operation {
			Cancellation:Cancellation { ExplicitToken },

			Effect:None,

			Identity:format!("VSCode.{Channel}.{}", self.Method),

			Invocation:match Asynchronous {
				true => "RequestResponse".to_string(),

				false => "Unspecified".to_string(),
			},

			Outcome:Outcome { Asynchronous, Type:ResultType },

			Parameter,

			Schema:Schema.to_string(),
		})
	}
}

use oxc_ast::ast;

use oxc_span::GetSpan;

use crate::Derive::Editor::Parse;

use crate::Derive::IPC::Project::Cancellation::Struct as Cancellation;
use crate::Derive::IPC::Project::Operation::Struct as Operation;
use crate::Derive::IPC::Project::Outcome::Struct as Outcome;
use crate::Derive::IPC::Project::Parameter::Struct as Parameter;
use crate::Derive::IPC::Project::Schema::Const as Schema;

use crate::Derive::IPC::Extract::Extractor::Struct;

use crate::Derive::IPC::Extract::Constant::Fn as Constant;

use crate::Derive::IPC::Extract::Named::Fn as Named;

use crate::Derive::IPC::Extract::Slice::Fn as Slice;
