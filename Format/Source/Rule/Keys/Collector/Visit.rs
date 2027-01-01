//! # Format::Rule::Keys::Collector::Visit: `impl Visit for Struct`
//!
//! ## Contract
//!
//! - `TraitImpl`: `impl Visit for Struct`
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Keys::Collector`; the parent module owns the
//!   shared contract.

impl<'a, 'ast> syn::visit::Visit<'ast> for KeysCollector<'a> {
	fn visit_expr_macro(&mut self, Node: &'ast syn::ExprMacro) {
		let Name = Node
			.mac
			.path
			.segments
			.last()
			.map(|Each| Each.ident.to_string())
			.unwrap_or_default();

		match Name.as_str() {
			"json" => self.Scan_Tokens(&Node.mac.tokens),

			_ => {},
		}

		syn::visit::visit_expr_macro(self, Node);
	}
}

use super::KeysCollector;
