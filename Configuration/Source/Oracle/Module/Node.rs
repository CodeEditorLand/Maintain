//! # Oracle::Module::Node: a declaration node, however the statement wraps it
//!
//! ## Contract
//!
//! - `Enum`: a declaration node, however the statement wraps it.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Module`; the parent module owns the shared contract.

/// A declaration node, however the statement wraps it.
pub(crate) enum Enum<'a, 'b> {

	Interface(&'b TSInterfaceDeclaration<'a>),

	Class(&'b Class<'a>),

	Enum(&'b TSEnumDeclaration<'a>),

	Alias(&'b TSTypeAliasDeclaration<'a>),
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Class,
	TSEnumDeclaration,
	TSInterfaceDeclaration,
	TSTypeAliasDeclaration,
};
