//! # ServiceGraph::ParseRustTypeNames: declared `struct` / `enum` / `pub type` names
//!
//! ## Contract
//!
//! - `Fn(Text) -> BTreeSet<String>`: uppercase-leading `struct` and `enum`
//!   names plus plain `pub type` names, read through `syn::parse_file`.
//!
//! ## Limits
//!
//! - `pub(crate) type` and non-uppercase names are not collected, matching the
//!   retired declaration form; text that does not parse yields an empty set.

/// Collect declared type names (`struct`, `enum`, `pub type`) from Rust text.
pub fn Fn(Text:&str) -> std::collections::BTreeSet<String> {

	let Ok(File) = syn::parse_file(Text) else {
		return std::collections::BTreeSet::new();
	};

	let mut Collector = Collector { Names:std::collections::BTreeSet::new() };

	syn::visit::Visit::visit_file(&mut Collector, &File);

	Collector.Names
}

struct Collector {

	Names:std::collections::BTreeSet<String>,
}

impl<'ast> syn::visit::Visit<'ast> for Collector {

	fn visit_item_struct(&mut self, Node:&'ast syn::ItemStruct) {
		Insert(&mut self.Names, &Node.ident.to_string());

		syn::visit::visit_item_struct(self, Node);
	}

	fn visit_item_enum(&mut self, Node:&'ast syn::ItemEnum) {
		Insert(&mut self.Names, &Node.ident.to_string());

		syn::visit::visit_item_enum(self, Node);
	}

	fn visit_item_type(&mut self, Node:&'ast syn::ItemType) {
		if matches!(Node.vis, syn::Visibility::Public(_)) {
			Insert(&mut self.Names, &Node.ident.to_string());
		}

		syn::visit::visit_item_type(self, Node);
	}
}

fn Insert(Names:&mut std::collections::BTreeSet<String>, Name:&str) {

	let Upper = Name
		.chars()
		.next()
		.map(|Character| Character.is_ascii_uppercase())
		.unwrap_or(false);

	if Upper {
		Names.insert(Name.to_string());
	}
}
