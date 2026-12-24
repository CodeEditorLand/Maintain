//! # Derive::Relay::Record::Table::ReadDeclaration: Read the `MethodTable`, `ScmSurfaces` and `AmbiguousNames` declarators.
//!
//! ## Contract
//!
//! - `Fn`: Read the `MethodTable`, `ScmSurfaces` and `AmbiguousNames` declarators.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record::Table`; the parent module owns the shared contract.

/// Read the `MethodTable`, `ScmSurfaces` and `AmbiguousNames` declarators.
pub(crate) fn Fn(
	Declaration:&ast::VariableDeclaration<'_>,

	Path:&str,

	Entry:&mut Vec<Entry::Struct>,

	ScmSurfaces:&mut BTreeSet<String>,

	Ambiguous:&mut BTreeSet<String>,

	Found:&mut bool,
) -> Result<(), Vec<String>> {
	for Declarator in &Declaration.declarations {
		let Name = match &Declarator.id {
			ast::BindingPattern::BindingIdentifier(Identifier) => {
				Identifier.name.as_str()
			},

			_ => continue,
		};

		match Name {
			"MethodTable" => {
				*Found = true;

				ReadTable(Declarator, Path, Entry)?;
			},

			"ScmSurfaces" => {
				*ScmSurfaces = ReadSet(Declarator, Path, Name)?;
			},

			"AmbiguousNames" => {
				*Ambiguous = ReadSet(Declarator, Path, Name)?;
			},

			_ => {},
		}
	}

	Ok(())
}

use oxc_ast::ast;

use std::collections::BTreeSet;


use crate::Derive::Relay::Record::Table::Struct;

use crate::Derive::Relay::Record::Table::ReadTable::Fn as ReadTable;

use crate::Derive::Relay::Record::Table::ReadSet::Fn as ReadSet;

use crate::Derive::Relay::Record::Entry;
