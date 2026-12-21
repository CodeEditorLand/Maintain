//! # Derive::Handler::Extract: every `pub async fn handle_*` in one module
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str) -> Result<Vec<Handler::Struct>, Vec<String>>`:
//!   parses the Rust source and returns one record per `pub async fn handle_*`
//!   item, in source order, with the wire name `Project::Wire` derives.
//! - `MUST` recognise the symbol by its syntax (`syn::ItemFn`, `pub`
//!   visibility, `async`, name prefix), never by regex (mechanism: `syn`
//!   visitor).
//! - `MUST` keep the declaration order of the file (mechanism: `Vec`).
//! - Refuses a source that does not parse with `Err(Vec<String>)` prefixed with
//!   `Path` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Recognises only the `pub async fn handle_*` spelling. Mountain's current
//!   ARRT handlers are `pub async fn Fn` exports dispatched by
//!   `WindServiceHandlers/DispatchMatch.rs`, so a tree that has migrated to
//!   that shape yields an empty set; that fact needs a dispatch-table
//!   derivation, not a wider spelling.
//! - Does not descend into trait default bodies or closures; only item
//!   functions (including those nested in modules and `impl` blocks).
//!
//! Cohesive mechanism: `Fn` and the private `Collector` visitor are one
//! selection pass over the parsed file.

use super::Project::{Handler, Wire};

/// Read every handler symbol in one Rust module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse.
pub fn Fn(Text:&str, Path:&str) -> Result<Vec<Handler::Struct>, Vec<String>> {
	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	let mut Collector = Collector { File:Path.to_string(), Found:Vec::new() };

	syn::visit::Visit::visit_file(&mut Collector, &Source);

	Ok(Collector.Found)
}

/// The one selection pass over the parsed file.
struct Collector {
	/// The repository-relative file the symbols were read from.
	File:String,

	/// The symbols found, in source order.
	Found:Vec<Handler::Struct>,
}

impl<'ast> syn::visit::Visit<'ast> for Collector {
	/// Record one item function whose spelling is a handler symbol.
	fn visit_item_fn(&mut self, Node:&'ast syn::ItemFn) {
		let Public = matches!(Node.vis, syn::Visibility::Public(_));

		let Async = Node.sig.asyncness.is_some();

		let Name = Node.sig.ident.to_string();

		if Public && Async && Name.starts_with("handle_") {
			self.Found.push(Handler::Struct {
				FunctionName:Name.clone(),

				WireName:Wire::Fn(&Name),

				File:self.File.clone(),
			});
		}

		syn::visit::visit_item_fn(self, Node);
	}
}
