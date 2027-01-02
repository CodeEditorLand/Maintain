//! # DeriveHandler::Handler::Extract::Record::Collector::ImplVisit: `syn::visit::Visit<'ast> for Collector<'_>` implementation
//!
//! ## Contract
//!
//! - `impl syn::visit::Visit<'ast> for Struct<'_>`: record one handler export
//!   per public item function: a legacy `pub async fn handle_*` symbol with the
//!   wire name `Project::Wire` derives, and a Mountain ARRT `pub [async] fn Fn`
//!   / `pub [async] fn Route` export under `WindServiceHandlers` with its
//!   `::`-joined module path and resolved, Descriptor-pinned or vocabulary/
//!   channel-derived wire name.
//! - `MUST` resolve an ARRT export's wire through the Descriptor-derived
//!   `Wires::Pins` first, then the vocabulary/channel table (`Wires::Resolve`),
//!   and otherwise treat the module as a derived helper leaf (skip it); no
//!   hand-maintained skip or override list exists.
//! - `MUST` keep declaration order (mechanism: `Vec` push order).
//!
//! ## Limits
//!
//! - One leaf of `DeriveHandler::Handler::Extract::Record::Collector`; the
//!   parent module owns the shared contract.
//! - Reads only item functions; a trait default body or a closure yields no
//!   row.

impl<'ast> syn::visit::Visit<'ast> for RecordCollector<'_> {
	/// Record one handler export item.
	fn visit_item_fn(&mut self, Node: &'ast syn::ItemFn) {
		let Name = Node.sig.ident.to_string();

		if matches!(Node.vis, syn::Visibility::Public(_)) {
			if Name.starts_with("handle_") {
				if Node.sig.asyncness.is_some() {
					self.Found.push(Handler::ProjectHandlerRow {
						FunctionName: Name.clone(),

						WireName: Wire::Fn(&Name),

						File: self.File.clone(),

						Module: String::new(),
					});
				}
			} else if Exports.contains(&Name.as_str()) {
				if let Some(Module) = &self.Module {
					let Resolved = match self.Wires {
						Some(Wires) => {
							match Wires.Pins.get(Module) {
								Some(Wire) => Some(Wire.clone()),

								None => Wires.Resolve(Module),
							}
						},

						None => Some(WireOf(Module)),
					};

					let Some(WireName) = Resolved else {
						// Derived helper leaf: exports Fn/Route but is neither
						// dispatched by the Mountain dispatcher nor resolvable
						// through the vocabulary/channel table.
						return;
					};

					self.Found.push(Handler::ProjectHandlerRow {
						FunctionName: Name,

						WireName,

						File: self.File.clone(),

						Module: Module.clone(),
					});
				}
			}
		}

		syn::visit::visit_item_fn(self, Node);
	}
}

use crate::Handler::{
	Extract::{
		Contract::Exports::Const as Exports,
		Read::WireOf::Fn as WireOf,
		Record::Collector::RecordCollector,
	},
	Project::{Handler, Wire},
};
