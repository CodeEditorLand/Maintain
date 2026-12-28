//! # ServiceGraph::ParseRustAliases: `use ... as Alias` bindings in Rust source
//!
//! ## Contract
//!
//! - `Fn(Text) -> BTreeMap<String, String>`: alias (uppercase-leading) -> path
//!   for plain `use path::Type as Alias;` and grouped/nested `use ...::{ ...,
//!   Type as Alias }` bindings; grouped bindings keep the path written inside
//!   the group.
//! - `MUST` parse the Rust through `syn::parse_file` and walk `syn::ItemUse`.
//!
//! ## Limits
//!
//! - Only `use` items are read; `as` casts in expressions are not aliases.
//! - Text that does not parse as Rust yields an empty map.

/// Collect `use ... as Alias` bindings: Alias -> path.
pub fn Fn(Text:&str) -> std::collections::BTreeMap<String, String> {

	let Ok(File) = syn::parse_file(Text) else {
		return std::collections::BTreeMap::new();
	};

	let mut Collector = Collector { Aliases:std::collections::BTreeMap::new() };

	syn::visit::Visit::visit_file(&mut Collector, &File);

	Collector.Aliases
}

struct Collector {

	Aliases:std::collections::BTreeMap<String, String>,
}

impl<'ast> syn::visit::Visit<'ast> for Collector {

	fn visit_item_use(&mut self, Node:&'ast syn::ItemUse) {
		CollectTree("", &Node.tree, &mut self.Aliases);

		syn::visit::visit_item_use(self, Node);
	}
}

fn CollectTree(
	Prefix:&str,

	Tree:&syn::UseTree,

	Aliases:&mut std::collections::BTreeMap<String, String>,
) {

	match Tree {
		syn::UseTree::Path(Path) => {
			let Next = match Prefix.is_empty() {
				true => Path.ident.to_string(),

				false => format!("{}::{}", Prefix, Path.ident),
			};

			CollectTree(&Next, &Path.tree, Aliases);
		},

		syn::UseTree::Rename(Rename) => {
			let Alias = Rename.rename.to_string();

			let Upper = Alias
				.chars()
				.next()
				.map(|Character| Character.is_ascii_uppercase())
				.unwrap_or(false);

			if Upper {
				let Target = match Prefix.is_empty() {
					true => Rename.ident.to_string(),

					false => format!("{}::{}", Prefix, Rename.ident),
				};

				Aliases.entry(Alias).or_insert(Target);
			}
		},

		syn::UseTree::Group(Group) => {
			for Item in &Group.items {
				CollectTree("", Item, Aliases);
			}
		},

		syn::UseTree::Name(_) | syn::UseTree::Glob(_) => {},
	}
}
