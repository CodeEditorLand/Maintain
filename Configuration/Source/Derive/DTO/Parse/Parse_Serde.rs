//! # Derive::DTO::Parse::Parse_Serde: Parse the serde attributes of one attribute list.
//!
//! ## Contract
//!
//! - `Fn`: Parse the serde attributes of one attribute list.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Parse`; the parent module owns the shared
//!   contract.

/// Parse the serde attributes of one attribute list.
pub(crate) fn Fn(Attrs:&[Attribute]) -> Serde_Info {

	let mut Info = Serde_Info::default();

	for Attr in Attrs {
		if !Attr.path().is_ident("serde") {
			continue;
		}

		let _ = Attr.parse_nested_meta(|Meta| {
			let Name = Meta
				.path
				.segments
				.last()
				.map(|Each| Each.ident.to_string())
				.unwrap_or_default();

			match Name.as_str() {
				"rename" => {
					if let Ok(Value) = Meta.value() {
						if let Ok(Lit) = Value.parse::<LitStr>() {
							Info.Rename = Some(Lit.value());
						}
					}
				},

				"rename_all" => {
					if let Ok(Value) = Meta.value() {
						if let Ok(Lit) = Value.parse::<LitStr>() {
							Info.Rename_All = Some(Lit.value());
						}
					}
				},

				"skip" => Info.Skip = true,

				"skip_serializing" => Info.Skip_Serializing = true,

				"skip_serializing_if" => {
					if let Ok(Value) = Meta.value() {
						if let Ok(Lit) = Value.parse::<LitStr>() {
							Info.Skip_Serializing_If = Some(Lit.value());
						}
					}
				},

				"flatten" => Info.Flatten = true,

				"transparent" => Info.Transparent = true,

				"tag" => {
					Info.Tagged = true;

					if let Ok(Value) = Meta.value() {
						let _ = Value.parse::<LitStr>();
					}
				},

				"default" => {
					if let Ok(Value) = Meta.value() {
						let _ = Value.parse::<LitStr>();
					}
				},

				"alias" => {
					if let Ok(Value) = Meta.value() {
						if let Ok(Lit) = Value.parse::<LitStr>() {
							Info.Aliases.push(Lit.value());
						}
					}
				},

				"with" | "serialize_with" | "deserialize_with" | "content" => {
					if let Ok(Value) = Meta.value() {
						let _ = Value.parse::<LitStr>();
					}
				},

				_ => {},
			}

			Ok(())
		});
	}

	Info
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

use crate::Derive::DTO::Raw::Serde_Info::Struct as Serde_Info;
