//! # Derive::DTO::Resolve::Raw_Type_Of: Reduce one `syn::Type` to a `Raw_Type`.
//!
//! ## Contract
//!
//! - `Fn`: Reduce one `syn::Type` to a `Raw_Type`.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Resolve`; the parent module owns the shared contract.

/// Reduce one `syn::Type` to a `Raw_Type`.
pub(crate) fn Fn(Type:&Type) -> Raw_Type {
	match Type {
		Type::Path(Path) => {
			let Segments:Vec<String> = Path
				.path
				.segments
				.iter()
				.map(|Each| Each.ident.to_string())
				.collect();

			let mut Args:Vec<Raw_Type> = Vec::new();

			if let Some(Last) = Path.path.segments.last() {
				if let PathArguments::AngleBracketed(Bracketed) =
					&Last.arguments
				{
					for Each in &Bracketed.args {
						if let GenericArgument::Type(Inner) = Each {
							Args.push(Fn(Inner));
						}
					}
				}
			}

			Raw_Type::Path(Segments, Args)
		},

		Type::Reference(Reference) => {
			Raw_Type::Ref(Box::new(Fn(&Reference.elem)))
		},

		Type::Tuple(Tuple) => {
			Raw_Type::Tuple(Tuple.elems.iter().map(Fn).collect())
		},

		Type::Slice(Slice) => {
			Raw_Type::Slice(Box::new(Fn(&Slice.elem)))
		},

		Type::Array(Array) => {
			Raw_Type::Array(Box::new(Fn(&Array.elem)))
		},

		Type::Paren(Paren) => Fn(&Paren.elem),

		Type::Group(Group) => Fn(&Group.elem),

		_ => Raw_Type::Other,
	}
}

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

use crate::Derive::DTO::Raw::Raw_Type::Enum as Raw_Type;
