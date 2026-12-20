//! # Derive::Command::Extract: registrations read structurally
//!
//! ## Contract
//!
//! - `Fn(Text, Path) -> Result<Extraction::Struct, Vec<String>>`: parses one
//!   TypeScript module and records top-level
//!   `CommandsRegistry.registerCommand`,
//!   `CommandsRegistry.registerCommandAlias` and `MenuRegistry.appendMenuItem`
//!   calls.
//! - `MUST` read `command.id` by property name, never by argument position
//!   (mechanism: `Property` lookup).
//! - `MUST` preserve source order in `Registration` and `Contribution`
//!   (mechanism: `Vec` push order).
//! - Refuses a registrar call whose identity is not a string literal or whose
//!   entry is not an object literal: recorded in `Extraction::Unresolved`
//!   (mechanism: `match`).
//! - Refuses a call nested inside a handler: only statement-level calls are
//!   read (mechanism: `match` over top-level `Program.body`).
//!
//! ## Limits
//!
//! - Does not read calls inside function bodies or nested blocks.
//! - Does not resolve an identifier, member expression or template identity.
//! - Does not classify registrar functions outside the three names above.
//!
//! Implementation detail: `Extractor`, `Ident`, `Text`, `Value` and
//! `Property` are used by `Fn` alone.

use oxc_ast::ast;

use crate::Derive::Editor::Parse;

use super::Project::{Contribution, Extraction, Registration};

/// Read one module's registration facts.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, as reported by
/// `Editor::Parse::Fn`.
pub fn Fn(Text:&str, Path:&str) -> Result<Extraction::Struct, Vec<String>> {

	Parse::Fn(Text, Path, Extractor)
}

/// The selection pass.
struct Extractor;

impl Parse::Visit<Extraction::Struct> for Extractor {

	fn Fn(
		&self,

		Program:&ast::Program<'_>,
	) -> Result<Extraction::Struct, Vec<String>> {
		let mut Registration:Vec<Registration::Struct> = Vec::new();

		let mut Contribution:Vec<Contribution::Struct> = Vec::new();

		let mut Unresolved:Vec<String> = Vec::new();

		for Each in &Program.body {
			match Each {
				ast::Statement::ExpressionStatement(Statement) => {
					let Call = match &Statement.expression {
						ast::Expression::CallExpression(Call) => Call,

						_ => continue,
					};

					let (Object, Called) = match &Call.callee {
						ast::Expression::StaticMemberExpression(Member) => {
							(
								M!(Ident(&Member.object) |> Default),

								Member.property.name.as_str().to_string(),
							)
						},

						_ => continue,
					};

					match (Object.as_str(), Called.as_str()) {
						("CommandsRegistry", "registerCommand") => {
							match Call.arguments.first().and_then(Text) {
								Some(Command) => {
									Registration.push(Registration::Struct {
										Command:Command.to_string(),

										Detail:None,

										Kind:"Command".to_string(),
									})
								},

								None => {
									Unresolved.push(format!(
										"{Object}.{Called}: command id is not \
										 a string literal"
									))
								},
							}
						},

						("CommandsRegistry", "registerCommandAlias") => {
							match (
								Call.arguments.first().and_then(Text),

								Call.arguments.get(1).and_then(Text),
							) {
								(Some(Command), Some(Target)) => {
									Registration.push(Registration::Struct {
										Command:Command.to_string(),

										Detail:Some(Target.to_string()),

										Kind:"Alias".to_string(),
									})
								},

								_ => {
									Unresolved.push(format!(
										"{Object}.{Called}: alias is not two \
										 string literals"
									))
								},
							}
						},

						("MenuRegistry", "appendMenuItem") => {
							let Menu = match Call.arguments.first() {
								Some(
									ast::Argument::StaticMemberExpression(
										Member,
									),
								) => Member.property.name.as_str().to_string(),

								_ => {
									Unresolved.push(format!(
										"{Object}.{Called}: menu identity is \
										 not a member expression"
									));

									continue;
								},
							};

							let Body = match Call.arguments.get(1) {
								Some(ast::Argument::ObjectExpression(Body)) => {
									Body
								},

								_ => {
									Unresolved.push(format!(
										"{Object}.{Called}: entry is not an \
										 object literal"
									));

									continue;
								},
							};

							let Group = Property(Body, "group")
								.and_then(Value)
								.map(str::to_string);

							let Command = match Property(Body, "command") {
								Some(ast::Expression::ObjectExpression(
									Inner,
								)) => {
									Property(Inner, "id")
										.and_then(Value)
										.map(str::to_string)
								},

								_ => None,
							};

							match Command {
								Some(Command) => {
									Contribution.push(Contribution::Struct {
										Command,

										Group,

										Menu,
									})
								},

								None => {
									Unresolved.push(format!(
										"{Object}.{Called}: entry has no \
										 resolvable command id"
									))
								},
							}
						},

						_ => Unresolved.push(format!("{Object}.{Called}")),
					}
				},

				_ => {},
			}
		}

		Ok(Extraction::Struct { Contribution, Registration, Unresolved })
	}
}

/// The identifier an expression is, when it is a bare one.
fn Ident(Expression:&ast::Expression<'_>) -> Option<String> {

	match Expression {
		ast::Expression::Identifier(Value) => {
			Some(Value.name.as_str().to_string())
		},

		_ => None,
	}
}

/// The string literal an argument is, when it is one.
fn Text<'a>(Argument:&'a ast::Argument<'a>) -> Option<&'a str> {

	match Argument {
		ast::Argument::StringLiteral(Value) => Value.value.as_str(),

		_ => None,
	}
}

/// The string literal an expression is, when it is one.
fn Value<'a>(Expression:&'a ast::Expression<'a>) -> Option<&'a str> {

	match Expression {
		ast::Expression::StringLiteral(Value) => Value.value.as_str(),

		_ => None,
	}
}

/// One named property of an object literal.
fn Property<'a>(
	Object:&'a ast::ObjectExpression<'a>,

	Name:&str,
) -> Option<&'a ast::Expression<'a>> {

	for Each in &Object.properties {
		match Each {
			ast::ObjectPropertyKind::ObjectProperty(Value) => {
				let Key = match &Value.key {
					ast::PropertyKey::StaticIdentifier(Ident) => {
						Ident.name.as_str()
					},

					// `PropertyKey` inherits the expression variants, so a
					// quoted key is a `StringLiteral` and not a separate
					// static variant.
					ast::PropertyKey::StringLiteral(Text) => {
						M!(Text.value.as_str() |> Default)
					},

					_ => continue,
				};

				match Key == Name {
					true => return Some(&Value.value),

					false => {},
				}
			},

			_ => {},
		}
	}

	None
}
