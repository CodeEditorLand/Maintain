//! # Derive::Channel::Extract::Relay::RelayExtractor::ImplVisit: `Parse::Visit::Trait<Vec<Relay::Struct>> for RelayExtractor` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit::Trait<Vec<Relay::Struct>> for RelayExtractor``: reads the
//!   top-level relay arrays of one TypeScript module.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Channel::Extract::Relay::RelayExtractor`; the parent
//!   module owns the shared contract.

impl crate::Derive::Editor::Parse::Visit::Trait<Vec<Relay::Struct>>
	for Struct<'_>
{
	fn Fn(
		&self,

		Program:&oxc_ast::ast::Program<'_>,
	) -> Result<Vec<Relay::Struct>, Vec<String>> {
		let mut Pairs:Vec<Relay::Struct> = Vec::new();

		for Each in &Program.body {
			match Each {
				oxc_ast::ast::Statement::VariableDeclaration(Value) => {
					for Declarator in &Value.declarations {
						match &Declarator.init {
							Some(
								oxc_ast::ast::Expression::ArrayExpression(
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

use crate::Derive::Channel::Extract::Relay::Collect::Fn as Collect;
use crate::Derive::Channel::Extract::Relay::RelayExtractor::Struct;
use crate::Derive::Channel::Project::Relay;
