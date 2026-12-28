//! # Derive::Diff::Extract::Read::Statement: Walk one statement for the factory object.
//!
//! ## Contract
//!
//! - `Fn`: Walk one statement for the factory object.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Diff::Extract::Read`; the parent module owns the
//!   shared contract.

/// Walk one statement for the factory object.
pub(crate) fn Fn(Value:&ast::Statement<'_>, Out:&mut Found) {

	match Value {
		ast::Statement::VariableDeclaration(Value) => Declarations(Value, Out),

		// `export const linesDiffComputers = {...}` - the declaration is
		// wrapped in an export node, so matching only the bare statement finds
		// nothing.
		ast::Statement::ExportDeclaration(Value) => {
			match &Value.declaration {
				ast::Declaration::VariableDeclaration(Value) => {
					Declarations(Value, Out)
				},

				_ => {},
			}
		},

		_ => {},
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Derive::Diff::Extract::{
	Contract::Found::Struct as Found,
	Read::Declarations::Fn as Declarations,
};
