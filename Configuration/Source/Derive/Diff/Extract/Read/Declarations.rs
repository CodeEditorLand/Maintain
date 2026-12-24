//! # Derive::Diff::Extract::Read::Declarations: Walk the declarators of one variable declaration.
//!
//! ## Contract
//!
//! - `Fn`: Walk the declarators of one variable declaration.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Diff::Extract::Read`; the parent module owns the shared contract.

/// Walk the declarators of one variable declaration.
pub(crate) fn Fn(Value:&ast::VariableDeclaration<'_>, Out:&mut Found) {
	for Declarator in &Value.declarations {
		match &Declarator.id {
			ast::BindingPattern::BindingIdentifier(Ident)
				if Ident.name == "linesDiffComputers" =>
			{
				match Unwrap(M!(Take_Some_Or(&Declarator.init, Each, continue)))
				{
					ast::Expression::ObjectExpression(Object) => {
						Members(&Object.properties, Out)
					},

					_ => {},
				}
			},

			_ => {},
		}
	}
}

use oxc_ast::ast;

use crate::Derive::Diff::Extract::Contract::Found::Struct as Found;

use crate::Derive::Diff::Extract::Read::Unwrap::Fn as Unwrap;

use crate::Derive::Diff::Extract::Read::Members::Fn as Members;
