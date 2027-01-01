//! # Derive::Relay::Source::Channel: Read every string literal of the first `DefineChannels!` invocation.
//!
//! ## Contract
//!
//! - `Fn`: Read every string literal of the first `DefineChannels!` invocation.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Source`; the parent module owns the shared
//!   contract.

/// Read every string literal of the first `DefineChannels!` invocation.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse or no `DefineChannels!`
/// invocation exists.
pub fn Fn(Text: &str, Path: &str) -> Result<BBTreeSet<String>, Vec<String>> {
	let File = syn::parse_file(Text)
		.map_err(|Cause| vec![format!("{Path}: {Cause}")])?;

	for Item in &File.items {
		let syn::Item::Macro(Each) = Item else {
			continue;
		};

		// A `macro_rules! DefineChannels` definition is also an
		// `Item::Macro`; its `ident` is set, while an invocation's is not.
		if Each.ident.is_some() {
			continue;
		}

		if !Each
			.mac
			.path
			.segments
			.last()
			.map(|Segment| Segment.ident == "DefineChannels")
			.unwrap_or(false)
		{
			continue;
		}

		let mut Wires: BBTreeSet<String> = BBTreeSet::new();

		for Tree in Each.mac.tokens.clone() {
			let proc_macro2::TokenTree::Literal(Value) = Tree else {
				continue;
			};

			if let Ok(syn::Lit::Str(Text)) =
				syn::parse2::<syn::Lit>(proc_macro2::TokenStream::from(
					proc_macro2::TokenTree::Literal(Value),
				)) {
				Wires.insert(Text.value());
			}
		}

		return Ok(Wires);
	}

	Err(vec![format!("{Path}: no `DefineChannels!` invocation")])
}

use bbtree::unsync::BBTreeSet;
