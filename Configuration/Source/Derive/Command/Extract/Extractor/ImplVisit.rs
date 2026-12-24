//! # Derive::Command::Extract::Extractor::ImplVisit: `Parse::Visit<Extraction::Struct> for Extractor` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit<Extraction::Struct> for Extractor``: `Parse::Visit<Extraction::Struct> for Extractor` implementation
//!
//! ## Limits
//!
//! - One leaf of `Derive::Command::Extract::Extractor`; the parent module owns the shared contract.

impl crate::Derive::Editor::Parse::Visit::Trait<crate::Derive::Command::Project::Extraction::Struct> for Struct {
	fn Fn(
		&self,

		Program:&ast::Program<'_>,
	) -> Result<crate::Derive::Command::Project::Extraction::Struct, Vec<String>> {
		let mut Registration:Vec<crate::Derive::Command::Project::Registration::Struct> = Vec::new();

		let mut Contribution:Vec<crate::Derive::Command::Project::Contribution::Struct> = Vec::new();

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
									Registration.push(crate::Derive::Command::Project::Registration::Struct {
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
									Registration.push(crate::Derive::Command::Project::Registration::Struct {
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
									Contribution.push(crate::Derive::Command::Project::Contribution::Struct {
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

		Ok(crate::Derive::Command::Project::Extraction::Struct { Contribution, Registration, Unresolved })
	}
}

use oxc_ast::ast;

use crate::Derive::Editor::Parse;

use crate::Derive::Command::Project::Contribution;
use crate::Derive::Command::Project::Extraction;
use crate::Derive::Command::Project::Registration;

use crate::Derive::Command::Extract::Extractor::Struct;

use crate::Derive::Command::Extract::Ident::Fn as Ident;

use crate::Derive::Command::Extract::Text::Fn as Text;

use crate::Derive::Command::Extract::Value::Fn as Value;

use crate::Derive::Command::Extract::Property::Fn as Property;
