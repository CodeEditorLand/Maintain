//! # Derive::Relay::Record::Table::ReadDeclaration: Read the generated `MainThreadMethodTable`, `MainThreadLegacyWireRows`, `MainThreadSCMSurfaces` and `MainThreadAmbiguousNames` declarators.
//!
//! ## Contract
//!
//! - `Fn`: Read the generated `MainThreadMethodTable`,
//!   `MainThreadLegacyWireRows`, `MainThreadSCMSurfaces` and
//!   `MainThreadAmbiguousNames` declarators.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record::Table`; the parent module owns the
//!   shared contract.

/// Read the generated `MainThreadMethodTable`, `MainThreadLegacyWireRows`,
/// `MainThreadSCMSurfaces` and `MainThreadAmbiguousNames` declarators.
pub fn Fn(
	Declaration: &ast::VariableDeclaration<'_>,

	Path: &str,

	Entry: &mut Vec<Entry::RecordEntryRow>,

	Legacy: &mut BBTreeMap<String, String>,

	SCMSurfaces: &mut BBTreeSet<String>,

	Ambiguous: &mut BBTreeSet<String>,

	Found: &mut bool,
) -> Result<(), Vec<String>> {
	for Declarator in &Declaration.declarations {
		let Name = match &Declarator.id {
			ast::BindingPattern::BindingIdentifier(Identifier) => {
				Identifier.name.as_str()
			},

			_ => continue,
		};

		match Name {
			"MainThreadMethodTable" => {
				*Found = true;

				ReadTable(Declarator, Path, Name, Entry)?;
			},

			"MainThreadLegacyWireRows" => {
				let mut Rows: Vec<Entry::RecordEntryRow> = Vec::new();

				ReadTable(Declarator, Path, Name, &mut Rows)?;

				for Row in Rows {
					Legacy.insert(Row.Key, Row.Wire);
				}
			},

			"MainThreadSCMSurfaces" => {
				*SCMSurfaces = ReadSet(Declarator, Path, Name)?;
			},

			"MainThreadAmbiguousNames" => {
				*Ambiguous = ReadSet(Declarator, Path, Name)?;
			},

			_ => {},
		}
	}

	Ok(())
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Relay::Record::{
	Entry,
	Table::{ReadSet::Fn as ReadSet, ReadTable::Fn as ReadTable, RecordTable},
};
