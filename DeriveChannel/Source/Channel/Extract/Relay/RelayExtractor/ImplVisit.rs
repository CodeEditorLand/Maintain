//! # DeriveChannel::Channel::Extract::Relay::RelayExtractor::ImplVisit: `Parse::Visit::Trait<Vec<Relay::Struct>> for RelayExtractor` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit::Trait<Vec<Relay::Struct>> for RelayExtractor``: reads
//!   the top-level relay arrays of one TypeScript module.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract::Relay::RelayExtractor`; the parent
//!   module owns the shared contract.

impl ::DeriveEditor::Editor::Parse::Visit::Trait<Vec<Relay::Struct>> for Struct<'_> {
	fn Fn(
		&self,

		Program:&Syntactic::TypeScript::Oxc::Ast::ast::Program<'_>,
	) -> Result<Vec<Relay::Struct>, Vec<String>> {
		let mut Pairs:Vec<Relay::Struct> = Vec::new();

		for Each in &Program.body {
			match Each {
				Syntactic::TypeScript::Oxc::Ast::ast::Statement::VariableDeclaration(Value) => {
					for Declarator in &Value.declarations {
						match &Declarator.init {
							Some(
								Syntactic::TypeScript::Oxc::Ast::ast::Expression::ArrayExpression(
									Array,
								),
							) => {
								Collect(
									&Array.elements,

									self.Events,

									&mut Pairs,
								)
							},

							_ => {},
						}
					}
				},

				_ => {},
			}
		}

		Ok(Pairs)
	}
}

use crate::Channel::{
	Extract::Relay::{Collect::Fn as Collect, RelayExtractor::Struct},
	Project::Relay,
};
