//! # Derive::IPC::Extract::Named: Whether a class binding is the selected class.
//!
//! ## Contract
//!
//! - `Fn`: Whether a class binding is the selected class.
//!
//! ## Limits
//!
//! - One leaf of `Derive::IPC::Extract`; the parent module owns the shared
//!   contract.

/// Whether a class binding is the selected class.
pub(crate) fn Fn(
	Identifier:&Option<ast::BindingIdentifier<'_>>,

	Name:&str,
) -> bool {

	match Identifier {
		Some(Each) => Each.name.as_str() == Name,

		None => false,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;
