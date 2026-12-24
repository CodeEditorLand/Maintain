//! # Derive::Handler::Extract::Record::Collector::ImplVisit: `syn::visit::Visit<'ast> for Collector<'_>` implementation
//!
//! ## Contract
//!
//! - `impl syn::visit::Visit<'ast> for Struct<'_>`: record one handler export
//!   per public item function: a legacy `pub async fn handle_*` symbol with the
//!   wire name `Project::Wire` derives, and a Mountain ARRT `pub [async] fn
//!   Fn` / `pub [async] fn Route` export under `WindServiceHandlers` with its
//!   `::`-joined module path and resolved, pinned or path-derived wire name.
//! - `MUST` refuse an ARRT export whose module has no unique vocabulary/channel
//!   match and no `Derive::Handler::Override` row by collecting it in
//!   `Unresolved`.
//! - `MUST` ignore an export in a module listed by
//!   `Derive::Handler::Extract::Contract::Skip`; those are shared helper leaves
//!   that export a public `Fn`/`Route` but are not ARRT handler modules.
//! - `MUST` keep declaration order (mechanism: `Vec` push order).
//!
//! ## Limits
//!
//! - One leaf of `Derive::Handler::Extract::Record::Collector`; the parent
//!   module owns the shared contract.
//! - Reads only item functions; a trait default body or a closure yields no
//!   row.

impl<'ast> syn::visit::Visit<'ast> for Struct<'_> {
	/// Record one handler export item.
	fn visit_item_fn(&mut self, Node:&'ast syn::ItemFn) {
		let Name = Node.sig.ident.to_string();

		if matches!(Node.vis, syn::Visibility::Public(_)) {
			if Name.starts_with("handle_") {
				if Node.sig.asyncness.is_some() {
					self.Found.push(Handler::Struct {
						FunctionName:Name.clone(),

						WireName:Wire::Fn(&Name),

						File:self.File.clone(),

						Module:String::new(),
					});
				}
			} else if Exports.contains(&Name.as_str()) {
				if let Some(Module) = &self.Module {
					if Skip.contains(&Module.as_str()) {
						return;
					}

					let Resolved = match self.Wires {
						Some(Wires) => {
							match crate::Derive::Handler::Override::Fn::Fn(Module) {
								Some(Wire) => Some(Wire.to_string()),

								None => Wires.Resolve(Module),
							}
						},

						None => Some(WireOf(Module)),
					};

					match Resolved {
						Some(WireName) => {
							self.Found.push(Handler::Struct {
								FunctionName:Name,

								WireName,

								File:self.File.clone(),

								Module:Module.clone(),
							});
						},

						None => {
							self.Unresolved.push(Module.clone());
						},
					}
				}
			}
		}

		syn::visit::visit_item_fn(self, Node);
	}
}

use crate::Derive::Handler::Extract::Contract::Exports::Const as Exports;

use crate::Derive::Handler::Extract::Contract::Skip::Const as Skip;

use crate::Derive::Handler::Extract::Read::WireOf::Fn as WireOf;

use crate::Derive::Handler::Override;

use crate::Derive::Handler::Project::Handler;
use crate::Derive::Handler::Project::Wire;

use crate::Derive::Handler::Extract::Record::Collector::Struct;
