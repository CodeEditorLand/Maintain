//! # Oracle::Build::ImportOf: one import declaration as a module edge
//!
//! ## Contract
//!
//! - `Fn(Statement:&ImportDeclaration) -> Import`: one import declaration as a
//!   module edge.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Build`; the parent module owns the shared contract.

/// One import declaration as a module edge.
pub(crate) fn Fn(Statement:&ImportDeclaration) -> Import {

	let mut Names:Vec<String> = Vec::new();

	match &Statement.specifiers {
		Some(It) => {
			for Each in It {
				match Each {
					ImportDeclarationSpecifier::ImportSpecifier(Inner) => {
						Names.push(NameOfExport(&Inner.imported));
					},

					ImportDeclarationSpecifier::ImportDefaultSpecifier(
						Inner,
					) => {
						Names.push(format!("default:{}", Inner.local.name));
					},

					ImportDeclarationSpecifier::ImportNamespaceSpecifier(
						Inner,
					) => {
						Names.push(format!("*:{}", Inner.local.name));
					},
				}
			}
		},

		None => {},
	}

	let TypeOnly = match Statement.import_kind {
		ImportOrExportKind::Type => true,

		_ => false,
	};

	Import {
		Names,

		Specifier:Statement.source.value.as_str().unwrap_or("").to_string(),

		TypeOnly,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	ImportDeclaration,
	ImportDeclarationSpecifier,
	ImportOrExportKind,
};

use crate::Oracle::{
	Build::NameOfExport::Fn as NameOfExport,
	Scan::Import::Struct as Import,
};
