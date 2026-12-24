//! # Derive::DTO::Derive::Read::Expand_Flatten: Expand `#[serde(flatten)]` fields in every family struct.
//!
//! ## Contract
//!
//! - `Fn`: Expand `#[serde(flatten)]` fields in every family struct.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Derive::Read`; the parent module owns the shared contract.

/// Expand `#[serde(flatten)]` fields in every family struct.
pub(crate) fn Fn(Families:&mut [Family_Model]) {
	let Snapshot:Vec<Family_Model> = Families.to_vec();

	for Family in Families.iter_mut() {
		let Lookup = |Target_Family:&str,

		              Target_Name:&str|
		 -> Option<Vec<Field_Model>> {
			let Source =
				Snapshot.iter().find(|Each| Each.Name == Target_Family)?;

			let Item =
				Source.Items.iter().find(|Each| Each.Name == Target_Name)?;

			Some(Item.Fields.clone())
		};

		for Item in Family.Items.iter_mut() {
			if !Item.Fields.iter().any(|Each| Each.Flatten) {
				continue;
			}

			let mut Expanded:Vec<Field_Model> = Vec::new();

			for Field in &Item.Fields {
				if !Field.Flatten {
					Expanded.push(Field.clone());

					continue;
				}

				let Fields = match &Field.Type {
					Ts_Shape::Named { Family, Name } => Lookup(Family, Name),

					_ => None,
				};

				match Fields {
					Some(Fields) => {
						for Each in Fields {
							Expanded.push(Each);
						}
					},

					None => Expanded.push(Field.clone()),
				}
			}

			Item.Fields = Expanded;
		}
	}
}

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

use crate::Derive::DTO::Model::Ts_Shape::Enum as Ts_Shape;

use crate::Derive::DTO::Model::Field_Model::Struct as Field_Model;

use crate::Derive::DTO::Model::Family_Model::Struct as Family_Model;
