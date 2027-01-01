//! # DeriveEditor::Editor::Extract::Import::Bindings::ImplVisit: `Parse::Visit<Vec<Binding>> for Bindings` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit<Vec<Binding>> for Bindings``:
//!   `Parse::Visit<Vec<Binding>> for Bindings` implementation
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Import::Bindings`; the parent
//!   module owns the shared contract.

impl crate::Editor::Parse::Visit::ParseVisit<Vec<Binding>> for ImportBindings {
	fn Fn(
		&self,

		Program: &ast::Program<'_>,
	) -> Result<Vec<Binding>, Vec<String>> {
		let mut Out: Vec<Binding> = Vec::new();

		for Each in &Program.body {
			let Declaration = match Each {
				ast::Statement::ImportDeclaration(Declaration) => Declaration,

				_ => continue,
			};

			let From = match Declaration.source.value.as_str() {
				Some(It) => It.to_string(),

				None => continue,
			};

			let Specifiers = match &Declaration.specifiers {
				Some(It) => It,

				None => continue,
			};

			for Each in Specifiers {
				match Each {
					ast::ImportDeclarationSpecifier::ImportSpecifier(
						Specifier,
					) => {

						Out.push(Binding {
							From:From.clone(),

							Name:(match &Specifier.imported {
							ast::ModuleExportName::IdentifierName(
								Identifier,
							) => Identifier.name.as_str(),

							ast::ModuleExportName::IdentifierReference(
								Identifier,
							) => Identifier.name.as_str(),

							ast::ModuleExportName::StringLiteral(Literal) => {
								match Literal.value.as_str() {
									Some(It) => It,

									None => continue,
								}
							},
						}).to_string(),

							Kind:Kind::Named,
						});
					},

					ast::ImportDeclarationSpecifier::ImportDefaultSpecifier(
						Specifier,
					) => {
						Out.push(Binding {
							From:From.clone(),

							Name:Specifier
								.local
								.name
								.as_str()
								.to_string(),

							Kind:Kind::Default,
						});
					},

					ast::ImportDeclarationSpecifier::ImportNamespaceSpecifier(
						Specifier,
					) => {
						Out.push(Binding {
							From:From.clone(),

							Name:Specifier
								.local
								.name
								.as_str()
								.to_string(),

							Kind:Kind::Namespace,
						});
					},
				}
			}
		}

		Ok(Out)
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Editor::Extract::Import::{
	Binding::ImportBinding as Binding,
	Bindings::ImportBindings,
	Kind::ImportKindEnum as Kind,
};
