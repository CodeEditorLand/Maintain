//! # DeriveSkyChannel::SkyChannel::RequestCollector::ImplVisit: `syn::visit::Visit<'ast>` for the request collector
//!
//! ## Contract
//!
//! - `impl syn::visit::Visit<'ast> for Struct<'a>`: records the
//!   `SendUserInterfaceRequest` calls, local bindings and macro token groups of
//!   one parsed module.

impl<'ast, 'a> syn::visit::Visit<'ast> for SkyChannelRequestCollector<'a> {

	/// Record a `SendUserInterfaceRequest` call (channel is argument 1).
	fn visit_expr_call(&mut self, Node:&'ast syn::ExprCall) {
		if let syn::Expr::Path(Value) = &*Node.func {
			if Value
				.path
				.segments
				.last()
				.map(|Each| {
					Each.ident.to_string() == "SendUserInterfaceRequest"
				})
				.unwrap_or(false)

			{
				self.Record(&Node.args, 1);
			}
		}

		syn::visit::visit_expr_call(self, Node);
	}

	/// Push a scope for a block, visit it, and drop its local bindings.
	fn visit_block(&mut self, Node:&'ast syn::Block) {
		self.Scopes.push(BBTreeMap::new());

		syn::visit::visit_block(self, Node);

		self.Scopes.pop();
	}

	/// Record a `let` binding whose initializer resolves to a `sky://` wire.
	fn visit_local(&mut self, Node:&'ast syn::Local) {
		if let (syn::Pat::Ident(Ident), Some(Init)) = (&Node.pat, &Node.init) {
			if let Some(Wire) = self.Wire(&Init.expr) {
				if Wire.starts_with("sky://") {
					if let Some(Scope) = self.Scopes.last_mut() {
						Scope.insert(Ident.ident.to_string(), Wire);
					}
				}
			}
		}

		syn::visit::visit_local(self, Node);
	}

	/// Descend into an expression-position macro's token stream for Rust the
	/// syntax tree cannot see (`effect!(run_time, { ... })`).
	fn visit_expr_macro(&mut self, Node:&'ast syn::ExprMacro) {
		super::super::RequestMacroTokens::Fn(
			&Node.mac.tokens,

			&self.File,

			self.Events,

			&mut self.Found,
		);

		syn::visit::visit_expr_macro(self, Node);
	}

	/// Descend into a statement-position macro's token stream.
	fn visit_stmt_macro(&mut self, Node:&'ast syn::StmtMacro) {
		super::super::RequestMacroTokens::Fn(
			&Node.mac.tokens,

			&self.File,

			self.Events,

			&mut self.Found,
		);

		syn::visit::visit_stmt_macro(self, Node);
	}

	/// Descend into an item-position macro's token stream.
	fn visit_item_macro(&mut self, Node:&'ast syn::ItemMacro) {
		super::super::RequestMacroTokens::Fn(
			&Node.mac.tokens,

			&self.File,

			self.Events,

			&mut self.Found,
		);

		syn::visit::visit_item_macro(self, Node);
	}
}

use bbtree::unsync::BBTreeMap;

use super::Struct::SkyChannelRequestCollector;
