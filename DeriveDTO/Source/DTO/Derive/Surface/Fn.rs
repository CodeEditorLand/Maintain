//! # DeriveDTO::DTO::Derive::Surface::Fn: Derive the Common DTO project and the Mountain classification.
//!
//! ## Contract
//!
//! - `Fn`: Derive the Common DTO project and the Mountain classification.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Derive::Surface`; the parent module owns the
//!   shared contract.

/// Derive the Common DTO project and the Mountain classification.
///
/// # Errors
///
/// Returns the manifest, source parse, name resolution or duplicate-name
/// refusal.
pub fn Fn(LandRoot: &Path) -> Result<Project, String> {
	let Manifest = Read_Families(LandRoot)?;

	let Classification = Read_Classification(LandRoot)?;

	let Raw = Parse_Families(LandRoot, &Manifest)?;

	// Assign one TypeScript name per item, driven by the manifest names.
	let mut Names: BBTreeMap<(String, String), String> = BBTreeMap::new();

	for (Family, Raw_Family) in Manifest.Families.iter().zip(Raw.iter()) {
		let mut Used: BBTreeMap<String, String> = BBTreeMap::new();

		let mut Assigned: BBTreeMap<usize, String> = BBTreeMap::new();

		for Name in Family.Structs {
			let Index = Find_Manifest_Item(&Raw_Family.Items, Name)?;

			let Ts_Name = Name.replace("::", "_");

			if let Some(Other) = Used.insert(Ts_Name.clone(), Name.to_string())
			{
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
	let mut Families: Vec<Family_Model> = Vec::new();

	for Raw_Family in &Raw {
		let mut Items: Vec<Item_Model> = Vec::new();

		let mut Imports: BBTreeSet<(String, String)> = BBTreeSet::new();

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

			let Fields: Vec<Field_Model> = Item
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
						Rust_Name: Field.Name.clone(),
						Wire_Name: Field.Wire_Name.clone(),
						Aliases: Field.Aliases.clone(),
						Optional: Field.Optional,
						Nullable: Field.Nullable,
						Flatten: Field.Flatten,
						Type,
					}
				})
				.collect();

			let Variants: Vec<Variant_Model> = Item
				.Variants
				.iter()
				.map(|Variant| {
					Variant_Model {
						Rust_Name: Variant.Name.clone(),
						Wire_Name: Variant.Wire_Name.clone(),
						Aliases: Variant.Aliases.clone(),
						Payload: Variant.Payload.as_ref().map(|Each| {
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
				Family: Item.Family.clone(),
				Key: Item.Key.clone(),
				Name,
				Kind: Item.Kind,
				Fields,
				Variants,
				Inner,
				Tagged: Item.Tagged,
			});
		}

		Families.push(Family_Model {
			Name: Raw_Family.Name.clone(),
			Outputs: Raw_Family.Outputs.clone(),
			Items,
			Imports: Imports.into_iter().collect(),
		});
	}

	// Expand flattened fields: a `#[serde(flatten)]` field's target struct
	// contributes its fields at the flatten position.
	Expand_Flatten(&mut Families);

	Ok(Project { Families, Classification })
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use syn::{Fields, Item, Type, parse::Parser as _};

use crate::DTO::{
	Derive::Read::{
		Collect_Imports::Fn as Collect_Imports,
		Expand_Flatten::Fn as Expand_Flatten,
		Read_Classification::Fn as Read_Classification,
		Read_Families::Fn as Read_Families,
	},
	Manifest::{
		Classification::ManifestClassification as Classification,
		Family::ManifestFamilyRow as Family,
		Outputs::ManifestOutputs as Outputs,
	},
	Model::{
		Family_Model::ModelFamily_Model as Family_Model,
		Field_Model::ModelField_Model as Field_Model,
		Item_Model::ModelItem_Model as Item_Model,
		Project::ModelProject as Project,
		Variant_Model::ModelVariant_Model as Variant_Model,
	},
	Parse::Parse_Families::Fn as Parse_Families,
	Raw::Raw_Family::RawRaw_Family as Raw_Family,
	Resolve::{
		Find_Manifest_Item::Fn as Find_Manifest_Item,
		Resolve_Type::Fn as Resolve_Type,
	},
};
