//! # Derive::Relay::Source::Routes::Literals::ImplVisit: `Visit<'ast> for Literals` implementation
//!
//! ## Contract
//!
//! - `impl `Visit<'ast> for Literals``: `Visit<'ast> for Literals`
//!   implementation
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Source::Routes::Literals`; the parent module
//!   owns the shared contract.

impl<'ast> Visit<'ast> for RoutesLiterals {

	fn visit_lit_str(&mut self, Node:&'ast syn::LitStr) {
		self.0.insert(Node.value());

		visit::visit_lit_str(self, Node);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use syn::visit::{self, Visit};

use crate::Relay::Source::Routes::Literals::RoutesLiterals;
