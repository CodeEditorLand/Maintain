//! # Derive::Registration::Extract::Walk::Statement: Walk one statement.
//!
//! ## Contract
//!
//! - `Fn`: walk one statement.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Registration::Extract::Walk`; the parent module owns
//!   the shared contract.

use oxc_ast::ast;

use crate::Derive::Registration::Extract::Found::Struct as Found;
use crate::Derive::Registration::Extract::Walk::Body::Fn as Body;
use crate::Derive::Registration::Extract::Walk::Expression::Fn as Expression;

/// Walk one statement.
pub(crate) fn Fn(Value:&ast::Statement<'_>, Out:&mut Found) {
	match Value {
		ast::Statement::ExpressionStatement(Each) => {
			Expression(&Each.expression, Out)
		},

		// Registrations are usually inside a setup function, not at file scope.
		ast::Statement::FunctionDeclaration(Each) => Body(Each, Out),

		ast::Statement::ExportDeclaration(Each) => {
			match &Each.declaration {
				ast::Declaration::FunctionDeclaration(Value) => {
					Body(Value, Out)
				},

				_ => {},
			}
		},

		_ => {},
	}
}
