//! # Derive::DTO::Derive::Surface::Fn: Derive the Common DTO project and the Mountain classification.
//!
//! ## Contract
//!
//! - `Fn`: Derive the Common DTO project and the Mountain classification.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Derive::Surface`; the parent module owns the shared contract.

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

use crate::Derive::DTO::Manifest::Family::Struct as Family;

use crate::Derive::DTO::Manifest::Outputs::Struct as Outputs;

use crate::Derive::DTO::Manifest::Classification::Struct as Classification;

use crate::Derive::DTO::Model::Field_Model::Struct as Field_Model;

use crate::Derive::DTO::Model::Variant_Model::Struct as Variant_Model;

use crate::Derive::DTO::Model::Item_Model::Struct as Item_Model;

use crate::Derive::DTO::Model::Family_Model::Struct as Family_Model;

use crate::Derive::DTO::Model::Project::Struct as Project;

use crate::Derive::DTO::Derive::Read::Read_Families::Fn as Read_Families;

use crate::Derive::DTO::Derive::Read::Read_Classification::Fn as Read_Classification;

use crate::Derive::DTO::Raw::Raw_Family::Struct as Raw_Family;

use crate::Derive::DTO::Resolve::Resolve_Type::Fn as Resolve_Type;

use crate::Derive::DTO::Resolve::Find_Manifest_Item::Fn as Find_Manifest_Item;

use crate::Derive::DTO::Parse::Parse_Families::Fn as Parse_Families;

use crate::Derive::DTO::Derive::Read::Collect_Imports::Fn as Collect_Imports;

use crate::Derive::DTO::Derive::Read::Expand_Flatten::Fn as Expand_Flatten;

/// Derive the Common DTO project and the Mountain classification.
///
/// # Errors
///
/// Returns the manifest, source parse, name resolution or duplicate-name
/// refusal.
pub fn Fn(LandRoot:&Path) -> Result<Project, String> {
	let Manifest = Read_Families(LandRoot)?;

	let Classification = Read_Classification(LandRoot)?;

	let Raw = Parse_Families(LandRoot, &Manifest)?;

	// Assign one TypeScript name per item, driven by the manifest names.
	let mut Names:BTreeMap<(String, String), String> = BTreeMap::new();

	for (Family, Raw_Family) in Manifest.Families.iter().zip(Raw.iter()) {
		let mut Used:BTreeMap<String, String> = BTreeMap::new();

		let mut Assigned:BTreeMap<usize, String> = BTreeMap::new();

		for Name in &Family.Structs {
			let Index = Find_Manifest_Item(&Raw_Family.Items, Name)?;

			let Ts_Name = Name.replace("::", "_");

			if let Some(Other) = Used.insert(Ts_Name.clone(), Name.clone()) {
				return Err(format!(
					"family `{}` TS name `{Ts_Name}` collides between `{Other}` and `{Name}`",
					Family.Name
				));
			}

			Assigned.insert(Index, Ts_Name);
		}

		for (Index, Item) in Raw_Family.Items.iter().enumerate() {
			let Ts_Name = match Assigned.get(&Index) {
				Some(Name) => Name.clone(),

				None => Item.Key.replace("::", "_"),
			};

			if !Assigned.contains_key(&Index) {
				if let Some(Other) =
					Used.insert(Ts_Name.clone(), Item.Key.clone())
				{
					return Err(format!(
						"family `{}` TS name `{Ts_Name}` collides between `{Other}` and `{}`",
						Family.Name, Item.Key
					));
				}
			}

			Names.insert((Item.Family.clone(), Item.Key.clone()), Ts_Name);
		}
	}

	// Resolve every item's field and variant types.
	let mut Families:Vec<Family_Model> = Vec::new();

	for Raw_Family in &Raw {
		let mut Items:Vec<Item_Model> = Vec::new();

		let mut Imports:BTreeSet<(String, String)> = BTreeSet::new();

		for Item in &Raw_Family.Items {
			let Module_Key = Item.Module.join("::");

			let Module_Imports = Raw_Family
				.Imports
				.get(&Module_Key)
				.cloned()
				.unwrap_or_default();

			let Name = Names
				.get(&(Item.Family.clone(), Item.Key.clone()))
				.cloned()
				.unwrap_or_else(|| Item.Key.replace("::", "_"));

			let Fields:Vec<Field_Model> = Item
				.Fields
				.iter()
				.map(|Field| {
					let Type = Resolve_Type(
						&Field.Type,
						&Item.Family,
						&Item.Module,
						&Module_Imports,
						&Names,
					);

					Field_Model {
						Rust_Name:Field.Name.clone(),
						Wire_Name:Field.Wire_Name.clone(),
						Optional:Field.Optional,
						Nullable:Field.Nullable,
						Flatten:Field.Flatten,
						Type,
					}
				})
				.collect();

			let Variants:Vec<Variant_Model> = Item
				.Variants
				.iter()
				.map(|Variant| {
					Variant_Model {
						Rust_Name:Variant.Name.clone(),
						Wire_Name:Variant.Wire_Name.clone(),
						Payload:Variant.Payload.as_ref().map(|Each| {
							Resolve_Type(
								Each,
								&Item.Family,
								&Item.Module,
								&Module_Imports,
								&Names,
							)
						}),
					}
				})
				.collect();

			let Inner = match (Item.Transparent, Fields.first()) {
				(true, Some(Field)) => Some(Field.Type.clone()),

				_ => None,
			};

			for Field in &Fields {
				Collect_Imports(&Field.Type, &Item.Family, &mut Imports);
			}

			for Variant in &Variants {
				if let Some(Payload) = &Variant.Payload {
					Collect_Imports(Payload, &Item.Family, &mut Imports);
				}
			}

			Items.push(Item_Model {
				Family:Item.Family.clone(),
				Key:Item.Key.clone(),
				Name,
				Kind:Item.Kind,
				Fields,
				Variants,
				Inner,
				Tagged:Item.Tagged,
			});
		}

		Families.push(Family_Model {
			Name:Raw_Family.Name.clone(),
			Outputs:Raw_Family.Outputs.clone(),
			Items,
			Imports:Imports.into_iter().collect(),
		});
	}

	// Expand flattened fields: a `#[serde(flatten)]` field's target struct
	// contributes its fields at the flatten position.
	Expand_Flatten(&mut Families);

	Ok(Project { Families, Classification })
}
