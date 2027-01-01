//! # DeriveEditor::Editor::Extract::Import::Imports::ImplVisit: `Parse::Visit<Vec<Import>> for Imports` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit<Vec<Import>> for Imports``: `Parse::Visit<Vec<Import>>
//!   for Imports` implementation
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Import::Imports`; the parent
//!   module owns the shared contract.

impl crate::Editor::Parse::Visit::ParseVisit<Vec<Import>> for ImportImports {
	fn Fn(
		&self,

		Program: &ast::Program<'_>,
	) -> Result<Vec<Import>, Vec<String>> {
		let mut Out: Vec<Import> = Vec::new();

		for Each in &Program.body {
			let Declaration = match Each {
				ast::Statement::ImportDeclaration(Declaration) => Declaration,

				_ => continue,
			};

			let From = M!(Declaration
				.source
				.value
				.as_str()
				|> Map(|Each| Each.to_string())
				|> Default);

			let Specifiers =
				M!(Take_Some_Or(&Declaration.specifiers, Specifiers, continue));

			for Each in Specifiers {
				Out.push(Import {
					From: From.clone(),
					Name: (match &(match Each {
						ast::ImportDeclarationSpecifier::ImportSpecifier(
							Specifier,
						) => Specifier,

						_ => continue,
					})
					.imported
					{
						ast::ModuleExportName::IdentifierName(Identifier) => {
							Identifier.name.as_str()
						},

						ast::ModuleExportName::IdentifierReference(
							Identifier,
						) => Identifier.name.as_str(),

						ast::ModuleExportName::StringLiteral(Literal) => {
							M!(Literal.value.as_str() |> Default)
						},
					})
					.to_string(),
				});
			}
		}

		Ok(Out)
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Editor::Extract::Import::{
	Import::ImportImport as Import,
	Imports::ImportImports,
};
