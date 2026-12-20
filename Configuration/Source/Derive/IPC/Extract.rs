//! # Derive::IPC::Extract: one upstream module into one operation record
//!
//! ## Contract
//!
//! - `Fn(Request) -> Result<Operation, Vec<String>>`: parses one module, finds
//!   the string constant named `Request.Constant`, the class named
//!   `Request.Class`, and the method named `Request.Method`, and returns one
//!   `Operation` record.
//! - `MUST` carry each parameter and result type as the annotation's own source
//!   text (mechanism: `Slice` over the annotation span).
//! - `MUST` build identity as `VSCode.<Channel>.<Method>` and mark a
//!   `Promise`-returning method `RequestResponse`, otherwise `Unspecified`
//!   (mechanism: `format!`/`starts_with`).
//! - `MUST` set `Cancellation::ExplicitToken` when any parameter type text
//!   contains `CancellationToken`.
//! - Refuses a missing constant, class or method, a non-string-literal
//!   constant, a parameter without a binding identifier or type annotation, and
//!   a method without a return type annotation with `Err(Vec<String>)`
//!   (mechanism: `Result` and `match`).
//!
//! ## Limits
//!
//! - Does not resolve types; `URI`, `Promise<IStat>` and unknown constructs
//!   stay verbatim.
//! - Does not read `Effect`; it is always `None`.
//! - Does not inspect inherited methods or class members other than direct
//!   `MethodDefinition` entries.
//! - Reads only top-level declarations and `export` wrappers; does not require
//!   the constant or class to be exported.
//!
//! Cohesive mechanism: `Request` and `Fn` are one extraction entry; the
//! private `Extractor`, `Constant`, `Named` and `Slice` helpers serve that
//! entry alone.

use oxc_ast::ast;

use oxc_span::GetSpan;

use crate::Derive::Editor::Parse;

use super::Project::{
	Cancellation::Cancellation,
	Operation::Operation,
	Outcome::Outcome,
	Parameter::Parameter,
	Schema,
};

/// What one extraction is asked for.
pub struct Request<'a> {

	/// The exact source text that was read.
	pub Text:&'a str,

	/// The repository-relative path it was read from.
	pub Path:&'a str,

	/// The constant that names the channel.
	pub Constant:&'a str,

	/// The class that declares the call site.
	pub Class:&'a str,

	/// The method to extract.
	pub Method:&'a str,
}

/// Extract one operation from one module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, the selected constant, class or
/// method is absent, or a parameter or return annotation is missing.
pub fn Fn(Request:&Request<'_>) -> Result<Operation, Vec<String>> {

	Parse::Fn(
		Request.Text,

		Request.Path,

		Extractor {
			Class:Request.Class,
			Constant:Request.Constant,
			Method:Request.Method,
			Text:Request.Text,
		},
	)
}

/// The selection pass.
struct Extractor<'a> {

	/// The exact source text, for annotation slices.
	Text:&'a str,

	/// The constant that names the channel.
	Constant:&'a str,

	/// The class that declares the call site.
	Class:&'a str,

	/// The method to extract.
	Method:&'a str,
}

impl Parse::Visit<Operation> for Extractor<'_> {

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

/// The string literal one declarator binds, when it is the selected name.
fn Constant(
	Declaration:&ast::VariableDeclaration<'_>,

	Name:&str,
) -> Result<Option<String>, Vec<String>> {

	for Each in &Declaration.declarations {
		let Declared = match &Each.id {
			ast::BindingPattern::BindingIdentifier(Identifier) => {
				Identifier.name.as_str()
			},

			_ => continue,
		};

		match Declared == Name {
			true => {
				return Ok(Some(match &Each.init {
					Some(ast::Expression::StringLiteral(Text)) => {
						M!(Text.value.as_str() |> Map(|Each| Each.to_string()) |> Default)
					},

					_ => {
						return Err(vec![format!(
							"constant `{Name}` has no string literal \
							 initialiser"
						)]);
					},
				}));
			},

			false => {},
		}
	}

	Ok(None)
}

/// Whether a class binding is the selected class.
fn Named(Identifier:&Option<ast::BindingIdentifier<'_>>, Name:&str) -> bool {

	match Identifier {
		Some(Each) => Each.name.as_str() == Name,

		None => false,
	}
}

/// The source text one span covers.
fn Slice(Text:&str, Span:oxc_span::Span) -> String {

	Text[Span.start as usize..Span.end as usize].to_string()
}
