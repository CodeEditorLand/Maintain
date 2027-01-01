//! # DeriveEditor::Editor::Extract::Import::Exports::ImplVisit: `Parse::Visit<Export> for Exports` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit<Export> for Exports``: `Parse::Visit<Export> for
//!   Exports` implementation
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Import::Exports`; the parent
//!   module owns the shared contract.

impl crate::Editor::Parse::Visit::ParseVisit<Export> for ImportExports {
	fn Fn(&self, Program: &ast::Program<'_>) -> Result<Export, Vec<String>> {
		// Every top-level class or enum declared in the module, exported or
		// not, so an out-of-line export (`class Name {}` then
		// `export { Name }` or `export default Name`) can be recognised.
		let mut Declared: Vec<String> = Vec::new();

		for Each in &Program.body {
			match Each {
				ast::Statement::ClassDeclaration(Declaration) => {
					if let Some(Identifier) = &Declaration.id {
						Declared.push(Identifier.name.as_str().to_string());
					}
				},

				ast::Statement::TSEnumDeclaration(Declaration) => {
					Declared.push(Declaration.id.name.as_str().to_string());
				},

				ast::Statement::ExportDeclaration(Export) => {
					match &Export.declaration {
						ast::Declaration::ClassDeclaration(Declaration) => {
							if let Some(Identifier) = &Declaration.id {
								Declared
									.push(Identifier.name.as_str().to_string());
							}
						},

						ast::Declaration::TSEnumDeclaration(Declaration) => {
							Declared
								.push(Declaration.id.name.as_str().to_string());
						},

						_ => {},
					}
				},

				_ => {},
			}
		}

		let mut Out = Export {
			All: Vec::new(),

			Class: Vec::new(),

			Default: None,

			Named: Vec::new(),
		};

		for Each in &Program.body {
			match Each {
				ast::Statement::ExportDeclaration(Export) => {
					match &Export.declaration {
						ast::Declaration::ClassDeclaration(Declaration) => {
							if let Some(Identifier) = &Declaration.id {
								Push(&mut Out, Identifier.name.as_str());
							}
						},

						ast::Declaration::TSEnumDeclaration(Declaration) => {
							Push(&mut Out, Declaration.id.name.as_str());
						},

						_ => {},
					}
				},

				ast::Statement::ExportDefaultDeclaration(Export) => {
					match &Export.declaration {
						ast::ExportDefaultDeclarationKind::ClassDeclaration(
							Declaration,
						) => {
							if let Some(Identifier) = &Declaration.id {
								Out.Default =
									Some(Identifier.name.as_str().to_string());
							}
						},

						ast::ExportDefaultDeclarationKind::Identifier(
							Identifier,
						) => {
							let Name = Identifier.name.as_str();

							if Declared.iter().any(|Each| Each.as_str() == Name)
							{
								Out.Default = Some(Name.to_string());
							}
						},

						_ => {},
					}
				},

				ast::Statement::ExportNamedDeclaration(Export) => {
					for Specifier in &Export.specifiers {
						let Exported = NameOf(&Specifier.exported);

						let Local = NameOf(&Specifier.local);

						if !Declared
							.iter()
							.any(|Each| Each.as_str() == Local.as_str())
						{
							continue;
						}

						if Exported == "default" {
							Out.Default = Some(Local);

							continue;
						}

						match Exported == Local {
							true => Push(&mut Out, &Exported),

							false => {
								Out.Named.push(Reexport {
									Exported,

									From: None,

									Local,
								});
							},
						}
					}
				},

				ast::Statement::ExportFromDeclaration(Export) => {
					let From =
						Export.source.value.as_str().unwrap_or("").to_string();

					if From.is_empty() {
						continue;
					}

					for Specifier in &Export.specifiers {
						Out.Named.push(Reexport {
							Exported: NameOf(&Specifier.exported),

							From: Some(From.clone()),

							Local: NameOf(&Specifier.local),
						});
					}
				},

				ast::Statement::ExportAllDeclaration(Export) => {
					if Export.exported.is_some() {
						continue;
					}

					let From =
						Export.source.value.as_str().unwrap_or("").to_string();

					if !From.is_empty() {
						Out.All.push(From);
					}
				},

				_ => {},
			}
		}

		Ok(Out)
	}
}

/// The name a module export name spells.
fn NameOf(Name: &ast::ModuleExportName<'_>) -> String {
	match Name {
		ast::ModuleExportName::IdentifierName(Identifier) => {
			Identifier.name.as_str().to_string()
		},

		ast::ModuleExportName::IdentifierReference(Identifier) => {
			Identifier.name.as_str().to_string()
		},

		ast::ModuleExportName::StringLiteral(Literal) => {
			Literal.value.as_str().unwrap_or("").to_string()
		},
	}
}

/// Record one exported type name once.
fn Push(Out: &mut Export, Name: &str) {
	if !Out.Class.iter().any(|Each| Each.as_str() == Name) {
		Out.Class.push(Name.to_string());
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Editor::Extract::Import::{
	Export::ImportExport as Export,
	Exports::ImportExports,
	Reexport::ImportReexport as Reexport,
};
