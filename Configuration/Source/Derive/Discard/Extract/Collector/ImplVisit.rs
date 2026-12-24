//! # Derive::Discard::Extract::Collector::ImplVisit: `syn::visit::Visit<'ast> for Collector` implementation
//!
//! ## Contract
//!
//! - `impl `syn::visit::Visit<'ast> for Collector``: `syn::visit::Visit<'ast> for Collector` implementation
//!
//! ## Limits
//!
//! - One leaf of `Derive::Discard::Extract::Collector`; the parent module owns the shared contract.

impl<'ast> syn::visit::Visit<'ast> for Struct {
	/// Record one `Discard::Ack(Reason::New("..."))` call expression.
	fn visit_expr_call(&mut self, Node:&'ast syn::ExprCall) {
		if let Some(Reason) = Reason_Of(Node) {
			self.Found.push(crate::Derive::Discard::Project::Record::Struct { Reason, File:self.File.clone() });
		}

		syn::visit::visit_expr_call(self, Node);
	}

	/// Descend into an expression-position macro's token stream.
	fn visit_expr_macro(&mut self, Node:&'ast syn::ExprMacro) {
		Scan_Tokens(&Node.mac.tokens, &self.File, &mut self.Found);

		syn::visit::visit_expr_macro(self, Node);
	}

	/// Descend into a statement-position macro's token stream.
	fn visit_stmt_macro(&mut self, Node:&'ast syn::StmtMacro) {
		Scan_Tokens(&Node.mac.tokens, &self.File, &mut self.Found);

		syn::visit::visit_stmt_macro(self, Node);
	}

	/// Descend into an item-position macro's token stream.
	fn visit_item_macro(&mut self, Node:&'ast syn::ItemMacro) {
		Scan_Tokens(&Node.mac.tokens, &self.File, &mut self.Found);

		syn::visit::visit_item_macro(self, Node);
	}
}

use crate::Derive::Discard::Project::Record;

use crate::Derive::Discard::Extract::Collector::Struct;

use crate::Derive::Discard::Extract::Reason_Of::Fn as Reason_Of;

use crate::Derive::Discard::Extract::Scan_Tokens::Fn as Scan_Tokens;
