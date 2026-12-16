//! # Derive::Command::Extract: registrations read structurally
//!
//! ## What this is
//!
//! The selection pass over one TypeScript module: every top-level call to a
//! recognised registrar becomes a registration or a contribution, and every
//! other registrar call is listed as unresolved.
//!
//! ## Why it exists
//!
//! `MenuRegistry.appendMenuItem` takes an object whose `group` can precede its
//! `command.id`. A first-literal rule reads the group as the command. Reading
//! the property named `command`, then the property named `id` inside it, is the
//! difference between the two.
//!
//! ## What it refuses
//!
//! - A nested call: only statement-level calls are read, so a call inside a
//!   handler body is not an external registration.
//! - A computed identity: an identifier, a member expression or a template is
//!   unresolved unless it is a string literal.
//! - A guessed property: `command.id` is read by name, not by position.
//!
//! Implementation detail: `Ident`, `Text` and `Property` are used by `Fn`
//! alone.

use FactoryMacro::T;
use oxc_ast::ast;

use crate::Derive::Editor::Parse;
use super::Project::{Contribution, Extraction, Registration};

/// Read one module's registration facts.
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
								T!(Ident(&Member.object) |> Default),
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
										Kind:"Command".to_string(),

										Command:Command.to_string(),

										Detail:None,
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
										Kind:"Alias".to_string(),

										Command:Command.to_string(),

										Detail:Some(Target.to_string()),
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
										Menu,

										Command,

										Group,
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

		Ok(Extraction::Struct { Registration, Contribution, Unresolved })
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
						T!(Text.value.as_str() |> Default)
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
