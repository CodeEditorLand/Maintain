//! # Derive::IPC::Extract: one upstream module into one operation record
//!
//! ## What this is
//!
//! The selection pass over a protocol client: read the exported constant that
//! names the channel, read the class that declares the call site, read the
//! method, and carry each annotation's own source text into the record.
//!
//! ## Why it exists
//!
//! A lowered type would be this vocabulary's guess about a type it may not
//! know. Carrying the source slice keeps `URI`, `Promise<IStat>` and any
//! construct the vocabulary cannot name exactly as written, so the consumer
//! sees the contract rather than an approximation of it.
//!
//! ## What it refuses
//!
//! - A missing constant, class or method: each is an error that names what was
//!   looked for, never an empty record.
//! - A constant that is not a string literal: the channel identity must be the
//!   source's own text.
//! - A parameter without an identifier or without a type: neither has a wire
//!   meaning this record can state.
//!
//! Implementation detail: `Constant`, `Named` and `Slice` are used by `Fn`
//! alone.

use oxc_ast::ast;
use oxc_span::GetSpan;

use crate::Derive::Editor::Parse;
use super::Project::{
	Cancellation::Cancellation,
	Operation::Operation,
	Outcome::Outcome,
	Parameter::Parameter,
	SCHEMA,
};

/// What one extraction is asked for.
pub struct Request<'a> {
	/// The exact source text that was read.
	pub Text:&'a str,

	/// The repository-relative path it was read from.
	pub Path:&'a str,

	/// The exported constant that names the channel.
	pub Constant:&'a str,

	/// The class that declares the call site.
	pub Class:&'a str,

	/// The method to extract.
	pub Method:&'a str,
}

/// Extract one operation from one module.
pub fn Fn(Request:&Request<'_>) -> Result<Operation, Vec<String>> {
	Parse::Fn(
		Request.Text,
		Request.Path,
		Extractor {
			Text:Request.Text,
			Constant:Request.Constant,
			Class:Request.Class,
			Method:Request.Method,
		},
	)
}

/// The selection pass.
struct Extractor<'a> {
	/// The exact source text, for annotation slices.
	Text:&'a str,

	/// The exported constant that names the channel.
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
						Some(ast::Declaration::ClassDeclaration(
							Declaration,
						)) => {
							match Named(&Declaration.id, self.Class) {
								true => Body = Some(&Declaration.body),

								false => {},
							}
						},

						Some(ast::Declaration::VariableDeclaration(
							Declaration,
						)) => {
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

		let Channel = match Channel {
			Some(Each) => Each,

			None => {
				return Err(vec![format!(
					"no string constant named `{}` in the selected module",
					self.Constant
				)]);
			},
		};

		let Body = match Body {
			Some(Each) => Each,

			None => {
				return Err(vec![format!(
					"no class named `{}` in the selected module",
					self.Class
				)]);
			},
		};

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

		let Method = match Found {
			Some(Each) => Each,

			None => {
				return Err(vec![format!(
					"no method named `{}` on class `{}`",
					self.Method, self.Class
				)]);
			},
		};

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

				Type,

				Required:!Each.optional,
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
			Schema:SCHEMA.to_string(),

			Identity:format!("VSCode.{Channel}.{}", self.Method),

			Invocation:match Asynchronous {
				true => "RequestResponse".to_string(),

				false => "Unspecified".to_string(),
			},

			Parameter,

			Outcome:Outcome { Type:ResultType, Asynchronous },

			Cancellation:Cancellation { ExplicitToken },

			Effect:None,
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
						Text.value.as_str().unwrap_or_default().to_string()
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
