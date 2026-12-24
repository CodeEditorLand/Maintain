//! # Derive::SkyChannel::Extract::Emit::Rust::RustCollector::ImplVisit: `syn::visit::Visit<'ast> for RustCollector<'a>` implementation
//!
//! ## Contract
//!
//! - `impl `syn::visit::Visit<'ast> for RustCollector<'a>``: records the emit
//!   calls, local bindings and macro token groups of one parsed module.
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Emit::Rust::RustCollector`; the
//!   parent module owns the shared contract.

use bbtree::unsync::BBTreeMap;

use crate::Derive::SkyChannel::Extract::Emit::Call::Emitter::Fn as Emitter;
use crate::Derive::SkyChannel::Extract::Emit::Call::Notify::Fn as Notify;
use crate::Derive::SkyChannel::Extract::Emit::Rust::MacroTokens::Fn as MacroTokens;
use crate::Derive::SkyChannel::Extract::Emit::Rust::RustCollector::Struct;

impl<'ast, 'a> syn::visit::Visit<'ast> for Struct<'a> {
	/// Record a free or path call whose callee is an emitter.
	fn visit_expr_call(&mut self, Node:&'ast syn::ExprCall) {
		let Name = match &*Node.func {
			syn::Expr::Path(Value) => {
				Value.path.segments.last().map(|Each| Each.ident.to_string())
			},

			_ => None,
		};

		if let Some(Name) = Name {
			if Name == "LogSkyEmit" {
				self.Record(&Node.args, 1);
			} else if Name == "Fn" && Notify(&Node.func) {
				self.Record(&Node.args, 1);
			} else if Name == "emit_to" {
				self.Record(&Node.args, 2);
			} else if Emitter(&Name) {
				let Before = self.Found.len();

				self.Record(&Node.args, 0);

				if self.Found.len() == Before {
					// An `Emit*` helper taking the handle first and the
					// channel second (`EmitSky(handle, channel, payload)`).
					self.Record(&Node.args, 1);
				}
			}
		}

		syn::visit::visit_expr_call(self, Node);
	}

	/// Record a method call whose method is an emitter.
	fn visit_expr_method_call(&mut self, Node:&'ast syn::ExprMethodCall) {
		let Name = Node.method.to_string();

		if Name == "emit_to" {
			self.Record(&Node.args, 1);
		} else if Emitter(&Name) {
			self.Record(&Node.args, 0);
		}

		syn::visit::visit_expr_method_call(self, Node);
	}

	/// Push a scope for a block, visit it, and drop its local bindings.
	fn visit_block(&mut self, Node:&'ast syn::Block) {
		self.Scopes.push(BBTreeMap::new());

		syn::visit::visit_block(self, Node);

		self.Scopes.pop();
	}

	/// Record a `let` binding whose initializer resolves to a `sky://` wire
	/// or a `format!` prefix.
	fn visit_local(&mut self, Node:&'ast syn::Local) {
		if let Some(Init) = &Node.init {
			let Name = match &Node.pat {
				syn::Pat::Ident(Ident) => Some(Ident.ident.to_string()),

				// A tuple binding (`let (Channel, Payload) = Helper(...)`)
				// names the channel first; the initializer resolves to the
				// helper's returned first element.
				syn::Pat::Tuple(Tuple) => {
					match Tuple.elems.first() {
						Some(syn::Pat::Ident(Ident)) => {
							Some(Ident.ident.to_string())
						},

						_ => None,
					}
				},

				_ => None,
			};

			if let Some(Name) = Name {
				if let Some(Wire) = self.Resolve(&Init.expr) {
					if Wire.Sky() {
						if let Some(Scope) = self.Scopes.last_mut() {
							Scope.insert(Name, Wire);
						}
					}
				}
			}
		}

		syn::visit::visit_local(self, Node);
	}

	/// Descend into an expression-position macro's token stream for Rust the
	/// syntax tree cannot see (macro DSLs such as `Compositional::Trigger!`).
	fn visit_expr_macro(&mut self, Node:&'ast syn::ExprMacro) {
		MacroTokens(
			&Node.mac.tokens,
			&self.File,
			self.Events,
			self.Consts,
			self.Tuples,
			self.Suffixes,
			&mut self.Found,
		);

		syn::visit::visit_expr_macro(self, Node);
	}

	/// Descend into a statement-position macro's token stream.
	fn visit_stmt_macro(&mut self, Node:&'ast syn::StmtMacro) {
		MacroTokens(
			&Node.mac.tokens,
			&self.File,
			self.Events,
			self.Consts,
			self.Tuples,
			self.Suffixes,
			&mut self.Found,
		);

		syn::visit::visit_stmt_macro(self, Node);
	}

	/// Descend into an item-position macro's token stream.
	fn visit_item_macro(&mut self, Node:&'ast syn::ItemMacro) {
		MacroTokens(
			&Node.mac.tokens,
			&self.File,
			self.Events,
			self.Consts,
			self.Tuples,
			self.Suffixes,
			&mut self.Found,
		);

		syn::visit::visit_item_macro(self, Node);
	}
}
