//! # DeriveFactKeys::FactKeys::LanguageFeatureChannels: channels routed by the language bridge
//!
//! ## Contract
//!
//! - `Fn(RouteSource) -> Result<Vec<String>, String>`: every `"language:*"`
//!   string literal of the authored `Route.rs`, in first-appearance order,
//!   unique.
//! - `MUST` read the Rust source through `syn::parse_file`, never a local
//!   regular expression over the text; comments are absent from the AST.
//! - Refuses text that does not parse as Rust.
//!
//! ## Limits
//!
//! - Every string literal outside an attribute with that prefix is treated as a
//!   routed channel; non-arm literals would be included.
//! - Attributes (including doc comments) are not visited, so a documented
//!   example never becomes a channel.

/// `"language:*"` channels routed by the language-feature bridge.
///
/// # Errors
///
/// Returns an error when `RouteSource` is not parseable Rust.
pub fn Fn(RouteSource: &str) -> Result<Vec<String>, String> {
	let File = syn::parse_file(RouteSource)
		.map_err(|Why| format!("Route.rs does not parse: {Why}"))?;

	let mut Collector = Collector { Seen: BBTreeSet::new(), Out: Vec::new() };

	syn::visit::Visit::visit_file(&mut Collector, &File);

	Ok(Collector.Out)
}

struct Collector {
	/// Names already emitted, so duplicates keep first-appearance order.
	Seen: BBTreeSet<String>,

	/// Names in first-appearance order.
	Out: Vec<String>,
}

impl<'ast> syn::visit::Visit<'ast> for Collector {
	/// Skip attributes so doc comments never contribute a literal.
	fn visit_attribute(&mut self, _Node: &'ast syn::Attribute) {}

	/// Record one string literal whose value starts with `language:`.
	fn visit_lit(&mut self, Node: &'ast syn::Lit) {
		if let syn::Lit::Str(Text) = Node {
			let Value = Text.value();

			if Value.starts_with("language:") && Value.len() > "language:".len()
			{
				if self.Seen.insert(Value.clone()) {
					self.Out.push(Value);
				}
			}
		}
	}
}

use bbtree::unsync::BBTreeSet;
