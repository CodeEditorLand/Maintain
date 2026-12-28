//! # Derive::Registration::Extract::Walk::Body: Walk one function body.
//!
//! ## Contract
//!
//! - `Fn`: walk one function body.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Registration::Extract::Walk`; the parent module owns
//!   the shared contract.

/// Walk one function body.
pub(crate) fn Fn(Value:&ast::Function<'_>, Out:&mut Found) {

	let Block = M!(Take_Some_Or(&Value.body, Each, return));

	for Each in &Block.statements {
		Statement(Each, Out);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Derive::Registration::Extract::{
	Found::Struct as Found,
	Walk::Statement::Fn as Statement,
};
