//! # Derive::DTO::Parse::Flatten_Use_Tree: Flatten one `use` tree into alias -> normalized path.
//!
//! ## Contract
//!
//! - `Fn`: Flatten one `use` tree into alias -> normalized path.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Parse`; the parent module owns the shared contract.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use syn::{
	Attribute,
	Fields,
	GenericArgument,
	Item,
	Lit,
	LitStr,
	PathArguments,
	Type,
	parse::Parser as _,
};

use crate::Derive::DTO::Parse::Normalize_Use::Fn as Normalize_Use;

/// Flatten one `use` tree into alias -> normalized path.
pub(crate) fn Fn(
	Tree:&syn::UseTree,

	Prefix:&[String],

	Module:&[String],

	Out:&mut BTreeMap<String, Vec<String>>,
) {
	match Tree {
		syn::UseTree::Path(Path) => {
			let mut Next = Prefix.to_vec();

			Next.push(Path.ident.to_string());

			Fn(&Path.tree, &Next, Module, Out);
		},

		syn::UseTree::Name(Name) => {
			let mut Full = Prefix.to_vec();

			Full.push(Name.ident.to_string());

			let Normalized = Normalize_Use(&Full, Module);

			Out.insert(Name.ident.to_string(), Normalized);
		},

		syn::UseTree::Rename(Rename) => {
			let mut Full = Prefix.to_vec();

			Full.push(Rename.ident.to_string());

			let Normalized = Normalize_Use(&Full, Module);

			Out.insert(Rename.rename.to_string(), Normalized);
		},

		syn::UseTree::Group(Group) => {
			for Each in &Group.items {
				Fn(Each, Prefix, Module, Out);
			}
		},

		syn::UseTree::Glob(_) => {},
	}
}
