//! # Query::Demand::Evaluation::NoImports::ImplVisit: refuse a module that carries an import

impl Visit<()> for super::Struct {

	fn Fn(
		&self,

		Program:&oxc_ast::ast::Program<'_>,
	) -> std::result::Result<(), Vec<String>> {
		match Program.body.iter().any(|Each| {
			matches!(Each, oxc_ast::ast::Statement::ImportDeclaration(_))
		}) {
			true => {
				Err(vec![
					"the import closure is not resolved by this pilot".into(),
				])
			},

			false => Ok(()),
		}
	}
}

use crate::Derive::Editor::Parse::Visit::Trait as Visit;
