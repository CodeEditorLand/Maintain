//! # Oracle::Build::NameOfExport: the text of an export or import name
//!
//! ## Contract
//!
//! - `Fn(Name:&ModuleExportName) -> String`: the text of an export or import
//!   name.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Build`; the parent module owns the shared contract.

/// The text of an export or import name.
pub(crate) fn Fn(Name:&ModuleExportName) -> String {

	match Name {
		ModuleExportName::IdentifierName(It) => It.name.to_string(),

		ModuleExportName::IdentifierReference(It) => It.name.to_string(),

		ModuleExportName::StringLiteral(It) => {
			It.value.as_str().unwrap_or("").to_string()
		},
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::ModuleExportName;
