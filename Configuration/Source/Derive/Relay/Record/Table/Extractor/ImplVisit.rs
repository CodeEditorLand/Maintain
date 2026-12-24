//! # Derive::Relay::Record::Table::Extractor::ImplVisit: `Parse::Visit<Struct> for Extractor<'_>` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit<Struct> for Extractor<'_>``: `Parse::Visit<Struct> for Extractor<'_>` implementation
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record::Table::Extractor`; the parent module owns the shared contract.

impl crate::Derive::Editor::Parse::Visit::Trait<Struct> for Extractor<'_> {
	fn Fn(&self, Program:&ast::Program<'_>) -> Result<Struct, Vec<String>> {
		let mut Entry:Vec<Entry::Struct> = Vec::new();

		let mut ScmSurfaces:BTreeSet<String> = BTreeSet::new();

		let mut Ambiguous:BTreeSet<String> = BTreeSet::new();

		let mut Found = false;

		for Statement in &Program.body {
			let Declaration = match Statement {
				ast::Statement::VariableDeclaration(Value) => Some(Value),

				ast::Statement::ExportDeclaration(Export) => {
					match &Export.declaration {
						ast::Declaration::VariableDeclaration(Value) => {
							Some(Value)
						},

						_ => None,
					}
				},

				_ => None,
			};

			let Some(Declaration) = Declaration else {
				continue;
			};

			ReadDeclaration(
				Declaration,
				self.Path,
				&mut Entry,
				&mut ScmSurfaces,
				&mut Ambiguous,
				&mut Found,
			)?;
		}

		if !Found {
			return Err(vec![format!(
				"{}: no `MethodTable` declaration",
				self.Path
			)]);
		}

		Ok(Struct { Ambiguous, Entry, ScmSurfaces })
	}
}

use oxc_ast::ast;

use std::collections::BTreeSet;


use crate::Derive::Editor::Parse;

use crate::Derive::Relay::Record::Table::Struct;

use crate::Derive::Relay::Record::Table::Extractor::Struct as Extractor;

use crate::Derive::Relay::Record::Table::ReadDeclaration::Fn as ReadDeclaration;


use crate::Derive::Relay::Record::Entry;
