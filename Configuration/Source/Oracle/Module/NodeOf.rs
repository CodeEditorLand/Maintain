//! # Oracle::Module::NodeOf: the declaration a statement carries
//!
//! ## Contract
//!
//! - `Fn(Each:&Statement) -> Option<Node>`: the declaration a statement
//!   carries, whether exported or not.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Module`; the parent module owns the shared contract.

/// The declaration a statement carries, whether exported or not.
pub(crate) fn Fn<'a, 'b>(Each:&'b Statement<'a>) -> Option<Node<'a, 'b>> {

	match Each {
		Statement::TSInterfaceDeclaration(It) => Some(Node::Interface(It)),

		Statement::ClassDeclaration(It) => Some(Node::Class(It)),

		Statement::TSEnumDeclaration(It) => Some(Node::Enum(It)),

		Statement::TSTypeAliasDeclaration(It) => Some(Node::Alias(It)),

		// Upstream exports nearly every declaration, so it arrives wrapped.
		Statement::ExportDeclaration(It) => {
			match &It.declaration {
				AstDeclaration::TSInterfaceDeclaration(Inner) => {
					Some(Node::Interface(Inner))
				},

				AstDeclaration::ClassDeclaration(Inner) => {
					Some(Node::Class(Inner))
				},

				AstDeclaration::TSEnumDeclaration(Inner) => {
					Some(Node::Enum(Inner))
				},

				AstDeclaration::TSTypeAliasDeclaration(Inner) => {
					Some(Node::Alias(Inner))
				},

				_ => None,
			}
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Declaration as AstDeclaration,
	Statement,
};

use crate::Oracle::Module::Node::Enum as Node;
