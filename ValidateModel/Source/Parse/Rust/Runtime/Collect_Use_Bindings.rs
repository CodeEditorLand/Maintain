//! # ValidateModel::Parse::Rust::Runtime::Collect_Use_Bindings: leaf

pub(in crate::Parse) fn Fn(
	Tree: &syn::UseTree,

	Root: Option<&str>,

	Out: &mut BBTreeSet<String>,
) {
	match Tree {
		syn::UseTree::Path(Path) => {
			let Name = Path.ident.to_string();

			let Root = match Root {
				Some(Root) => Root.to_string(),

				None => Name.clone(),
			};

			if Is_Parser_Crate_Name(&Root) {
				return;
			}

			Fn(&Path.tree, Some(Root.as_str()), Out);
		},

		syn::UseTree::Name(Name) => {
			if !Root.map(Is_Parser_Crate_Name).unwrap_or(false) {
				Out.insert(Name.ident.to_string());
			}
		},

		syn::UseTree::Rename(Rename) => {
			if !Root.map(Is_Parser_Crate_Name).unwrap_or(false) {
				Out.insert(Rename.rename.to_string());
			}
		},

		syn::UseTree::Group(Group) => {
			for Item in &Group.items {
				Fn(Item, Root, Out);
			}
		},

		syn::UseTree::Glob(_) => {},
	}
}

use bbtree::unsync::{BBTreeSet};

use crate::Parse::Rust::Runtime::Is_Parser_Crate_Name::Fn as Is_Parser_Crate_Name;
