//! # Derive::DTO::Derive::Surface::Mountain_Item: Parse one mapped Mountain serde item.
//!
//! ## Contract
//!
//! - `Fn`: Parse one mapped Mountain serde item.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Derive::Surface`; the parent module owns the shared contract.

/// Parse one mapped Mountain serde item.
///
/// # Errors
///
/// Returns a message when the source is unreadable, unparseable or declares
/// no item with the requested name.
pub fn Fn(
	LandRoot:&Path,

	Path:&str,

	Struct:&str,
) -> Result<Mountain_Item, String> {
	let At = LandRoot.join(Path);

	let Text = std::fs::read_to_string(&At)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	let Parsed = syn::parse_file(&Text)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	for Item in &Parsed.items {
		match Item {
			syn::Item::Struct(Struct_Item)
				if Struct_Item.ident.to_string() == Struct =>
			{
				let Serde = Parse_Serde(&Struct_Item.attrs);

				let mut Rust_Fields = Vec::new();

				let mut Wire_Fields = Vec::new();

				if let Fields::Named(Named) = &Struct_Item.fields {
					for Field in &Named.named {
						let Some(Ident) = &Field.ident else {
							continue;
						};

						let Field_Serde = Parse_Serde(&Field.attrs);

						if Field_Serde.Skip || Field_Serde.Skip_Serializing {
							continue;
						}

						let Rust_Name = Ident.to_string();

						let Wire_Name =
							Field_Serde.Rename.clone().unwrap_or_else(|| {
								Wire_Field(
									&Rust_Name,
									Serde.Rename_All.as_deref(),
								)
							});

						Rust_Fields.push(Rust_Name);

						Wire_Fields.push(Wire_Name);
					}
				}

				return Ok(Mountain_Item {
					Kind:Item_Kind::Struct,
					Rust_Fields,
					Wire_Fields,
					Rust_Variants:Vec::new(),
					Wire_Variants:Vec::new(),
				});
			},

			syn::Item::Enum(Enum_Item)
				if Enum_Item.ident.to_string() == Struct =>
			{
				let Serde = Parse_Serde(&Enum_Item.attrs);

				let mut Rust_Variants = Vec::new();

				let mut Wire_Variants = Vec::new();

				for Variant in &Enum_Item.variants {
					let Variant_Serde = Parse_Serde(&Variant.attrs);

					if Variant_Serde.Skip || Variant_Serde.Skip_Serializing {
						continue;
					}

					let Rust_Name = Variant.ident.to_string();

					let Wire_Name =
						Variant_Serde.Rename.clone().unwrap_or_else(|| {
							Wire_Variant(
								&Rust_Name,
								Serde.Rename_All.as_deref(),
							)
						});

					Rust_Variants.push(Rust_Name);

					Wire_Variants.push(Wire_Name);
				}

				return Ok(Mountain_Item {
					Kind:Item_Kind::Enum,
					Rust_Fields:Vec::new(),
					Wire_Fields:Vec::new(),
					Rust_Variants,
					Wire_Variants,
				});
			},

			_ => {},
		}
	}

	Err(format!("{}: item `{Struct}` is not declared", At.display()))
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

use crate::Derive::DTO::Model::Item_Kind::Enum as Item_Kind;

use crate::Derive::DTO::Model::Mountain_Item::Struct as Mountain_Item;

use crate::Derive::DTO::Parse::Parse_Serde::Fn as Parse_Serde;

use crate::Derive::DTO::Wire::Name::Wire_Field::Fn as Wire_Field;

use crate::Derive::DTO::Wire::Name::Wire_Variant::Fn as Wire_Variant;

use crate::Derive::DTO::Wire::Fields::Wire_Fields::Fn as Wire_Fields;

use crate::Derive::DTO::Wire::Fields::Rust_Fields::Fn as Rust_Fields;

use crate::Derive::DTO::Wire::Fields::Wire_Variants::Fn as Wire_Variants;

use crate::Derive::DTO::Wire::Fields::Rust_Variants::Fn as Rust_Variants;
