//! # CodegenContract::Generator::DTO::TypeScript::Decl: map one derived DTO item
//!
//! ## Contract
//!
//! - `Fn(Item:&Item_Model) -> Type_Decl`: map one derived DTO item to a typed
//!   declaration row.

/// Map one derived DTO item to a typed declaration row.
pub fn Fn(Item:&Item_Model) -> Type_Decl {
	match Item.Kind {
		Item_Kind::Struct => {
			match &Item.Inner {
				Some(Inner) => {
					Type_Decl {
						Name:Item.Name.clone(),

						Export:true,

						Members:Vec::new(),

						Alias:Some(super::Shape::Fn(Inner)),
					}
				},

				None => {
					Type_Decl {
						Name:Item.Name.clone(),

						Export:true,

						Members:Item
							.Fields
							.iter()
							.map(super::Member::Fn)
							.collect(),

						Alias:None,
					}
				},
			}
		},

		Item_Kind::Enum => {
			if Item.Variants.iter().any(|Each| Each.Payload.is_some())
				&& Item.Tagged
			{
				let Items:Vec<Type_Model> = Item
					.Variants
					.iter()
					.map(|Each| {
						match &Each.Payload {
							Some(Payload) => super::Shape::Fn(Payload),

							None => Type_Model::Literal(Each.Wire_Name.clone()),
						}
					})
					.collect();

				Type_Decl {
					Name:Item.Name.clone(),

					Export:true,

					Members:Vec::new(),

					Alias:Some(Type_Model::Union(Items)),
				}
			} else {
				let Items:Vec<Type_Model> = Item
					.Variants
					.iter()
					.map(|Each| Type_Model::Literal(Each.Wire_Name.clone()))
					.collect();

				Type_Decl {
					Name:Item.Name.clone(),

					Export:true,

					Members:Vec::new(),

					Alias:Some(Type_Model::Union(Items)),
				}
			}
		},
	}
}

use Syntactic::TypeScript::Model::{
	Declare::Type_Decl::Struct as Type_Decl,
	Type::Enum as Type_Model,
};
use ::DeriveDTO::DTO::Model::{
	Item_Kind::Enum as Item_Kind,
	Item_Model::Struct as Item_Model,
};
