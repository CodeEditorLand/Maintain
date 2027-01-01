//! # Derive::Relay::Record::Table::Extractor::ImplVisit: `Parse::Visit<Struct> for Extractor<'_>` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit<Struct> for Extractor<'_>``: `Parse::Visit<Struct> for
//!   Extractor<'_>` implementation
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record::Table::Extractor`; the parent module
//!   owns the shared contract.

impl ::DeriveEditor::Editor::Parse::Visit::ParseVisit<RecordTable> for Extractor<'_> {

	fn Fn(&self, Program:&ast::Program<'_>) -> Result<RecordTable, Vec<String>> {
		let mut Entry:Vec<Entry::RecordEntryRow> = Vec::new();

		let mut Legacy:BBTreeMap<String, String> = BBTreeMap::new();

		let mut SCMSurfaces:BBTreeSet<String> = BBTreeSet::new();

		let mut Ambiguous:BBTreeSet<String> = BBTreeSet::new();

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

				&mut Legacy,

				&mut SCMSurfaces,

				&mut Ambiguous,

				&mut Found,
			)?;
		}

		if !Found {
			return Err(vec![format!(
				"{}: no `MainThreadMethodTable` declaration",

				self.Path
			)]);
		}

		Ok(RecordTable { Ambiguous, Entry, Legacy, SCMSurfaces })
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::{
	Relay::Record::{
		Entry,
		Table::{
			Extractor::TableExtractorRow as Extractor,
			ReadDeclaration::Fn as ReadDeclaration,
			RecordTable,
		},
	},
};

use ::DeriveEditor::Editor::Parse;
