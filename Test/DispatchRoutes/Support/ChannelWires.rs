//! # Test::DispatchRoutes::Support::ChannelWires: Read every wire string in `Channel.rs`'s `DefineChannels!` table.

/// Read every wire string in `Channel.rs`'s `DefineChannels!` table.
pub(crate) fn Fn(Text:&str) -> Result<BBTreeSet<String>, String> {

	let File = syn::parse_file(Text).map_err(|Cause| Cause.to_string())?;

	let mut Wires = BBTreeSet::new();

	for Item in &File.items {
		if let Item::Macro(Each) = Item {
			if Each
				.mac
				.path
				.segments
				.last()
				.map(|Segment| Segment.ident == "DefineChannels")
				.unwrap_or(false)

			{
				// The macro body is `Variant => "wire", ...`; only string
				// literals sit at the top level of its token stream.
				for Tree in Each.mac.tokens.clone() {
					if let proc_macro2::TokenTree::Literal(Value) = Tree {
						if let Ok(Lit::Str(Text)) =
							syn::parse2::<Lit>(proc_macro2::TokenStream::from(
								proc_macro2::TokenTree::Literal(Value),
							)) {
							Wires.insert(Text.value());
						}
					}
				}
			}
		}
	}

	Ok(Wires)
}

use bbtree::unsync::BBTreeSet;

use syn::{Item, Lit};
