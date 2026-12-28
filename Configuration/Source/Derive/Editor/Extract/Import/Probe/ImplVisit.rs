//! # Derive::Editor::Extract::Import::Probe::ImplVisit: `Parse::Visit<bool> for Probe<'_>` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit<bool> for Probe<'_>``: `Parse::Visit<bool> for
//!   Probe<'_>` implementation
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Import::Probe`; the parent module
//!   owns the shared contract.

impl crate::Derive::Editor::Parse::Visit::Trait<bool> for Struct<'_> {

	fn Fn(&self, Program:&ast::Program<'_>) -> Result<bool, Vec<String>> {
		for Each in &Program.body {
			match &(match &(match Each {
				ast::Statement::ExportDeclaration(Export) => Export,

				_ => continue,
			})
			.declaration
			{
				ast::Declaration::ClassDeclaration(Declaration) => Declaration,

				_ => continue,
			})
			.id
			{
				Some(Identifier) if Identifier.name.as_str() == self.Type => {
					return Ok(true);
				},

				_ => {},
			}
		}

		Ok(false)
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Derive::Editor::Extract::Import::Probe::Struct;
