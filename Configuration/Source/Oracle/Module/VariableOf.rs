//! # Oracle::Module::VariableOf: the variable statement a statement carries
//!
//! ## Contract
//!
//! - `Fn(Each:&Statement) -> Option<&VariableDeclaration>`: the variable
//!   statement a statement carries, whether exported or not.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Module`; the parent module owns the shared contract.

/// The variable statement a statement carries, whether exported or not.
pub(crate) fn Fn<'a, 'b>(
	Each:&'b Statement<'a>,
) -> Option<&'b VariableDeclaration<'a>> {

	match Each {
		Statement::VariableDeclaration(It) => Some(It),

		Statement::ExportDeclaration(It) => {
			match &It.declaration {
				AstDeclaration::VariableDeclaration(Inner) => Some(Inner),

				_ => None,
			}
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Declaration as AstDeclaration,
	Statement,
	VariableDeclaration,
};
