//! # CodegenDTO::Generator::DTO::TypeScript::Decl: map one derived DTO item
//!
//! ## Contract
//!
//! - `Fn(Item:&Item_Model) -> Vec<Type_Decl>`: map one derived DTO item to its
//!   typed declaration rows. A record struct becomes the canonical Container
//!   row triple: `<Name>Body` interface (serialized fields), `<Name>Kind`
//!   interface extending `Kind` (Body/Name/Facets slots) and `<Name> =
//!   Container<<Name>Kind>` alias. A newtype struct or enum stays a value-alias
//!   declaration (atoms are slot payloads, not rows).

/// Map one derived DTO item to its typed declaration rows.
pub fn Fn(Item: &Item_Model) -> Vec<Type_Decl> {
	match Item.Kind {
		Item_Kind::Struct => {
			match &Item.Inner {
				Some(Inner) => {
					vec![New_Type_Decl(Type_Decl_Body {
						Name: Item.Name.clone(),

						Export: true,

						Members: Vec::new(),

						Extends: Vec::new(),

						Alias: Some(super::Shape::Fn(Inner)),

						Doc: None,

						Type_Params: Vec::new(),
					})]
				},

				None => {
					let Body_Name = format!("{}Body", Item.Name);

					let Kind_Name = format!("{}Kind", Item.Name);

					vec![
						New_Type_Decl(Type_Decl_Body {
							Name: Body_Name.clone(),

							Export: true,

							Members: Item
								.Fields
								.iter()
								.map(super::Member::Fn)
								.collect(),

							Extends: Vec::new(),

							Alias: None,

							Doc: None,

							Type_Params: Vec::new(),
						}),
						New_Type_Decl(Type_Decl_Body {
							Name: Kind_Name.clone(),

							Export: true,

							Members: vec![
								New_Type_Member(Type_Member_Body {
									Name: String::from("Body"),

									Type: Type_Model::Named(Body_Name),

									Optional: false,

									Readonly: false,

									Doc: None,

									Method: None,
								}),
								New_Type_Member(Type_Member_Body {
									Name: String::from("Name"),

									Type: Type_Model::Literal(
										Item.Name.clone(),
									),

									Optional: false,

									Readonly: false,

									Doc: None,

									Method: None,
								}),
								New_Type_Member(Type_Member_Body {
									Name: String::from("Facets"),

									Type: Type_Model::Named(String::from(
										"NoFacets",
									)),

									Optional: false,

									Readonly: false,

									Doc: None,

									Method: None,
								}),
							],

							Extends: vec![String::from("Kind")],

							Alias: None,

							Doc: None,

							Type_Params: Vec::new(),
						}),
						New_Type_Decl(Type_Decl_Body {
							Name: Item.Name.clone(),

							Export: true,

							Members: Vec::new(),

							Extends: Vec::new(),

							Alias: Some(Type_Model::Generic(
								String::from("Container"),
								vec![Type_Model::Named(Kind_Name)],
							)),

							Doc: None,

							Type_Params: Vec::new(),
						}),
					]
				},
			}
		},

		Item_Kind::Enum => {
			if Item.Variants.iter().any(|Each| Each.Payload.is_some())
				&& Item.Tagged
			{
				let Items: Vec<Type_Model> = Item
					.Variants
					.iter()
					.map(|Each| {
						match &Each.Payload {
							Some(Payload) => super::Shape::Fn(Payload),

							None => Type_Model::Literal(Each.Wire_Name.clone()),
						}
					})
					.collect();

				vec![New_Type_Decl(Type_Decl_Body {
					Name: Item.Name.clone(),

					Export: true,

					Members: Vec::new(),

					Extends: Vec::new(),

					Alias: Some(Type_Model::Union(Items)),

					Doc: None,

					Type_Params: Vec::new(),
				})]
			} else {
				let Items: Vec<Type_Model> = Item
					.Variants
					.iter()
					.map(|Each| Type_Model::Literal(Each.Wire_Name.clone()))
					.collect();

				vec![New_Type_Decl(Type_Decl_Body {
					Name: Item.Name.clone(),

					Export: true,

					Members: Vec::new(),

					Extends: Vec::new(),

					Alias: Some(Type_Model::Union(Items)),

					Doc: None,

					Type_Params: Vec::new(),
				})]
			}
		},
	}
}

use Syntactic::TypeScript::Model::{
	Declare::{
		Type_Decl::{
			Body as Type_Decl_Body,
			DeclareType_Decl as Type_Decl,
			New as New_Type_Decl,
		},
		Type_Member::{Body as Type_Member_Body, New as New_Type_Member},
	},
	Type::TypeScriptModelEnum as Type_Model,
};
use ::DeriveDTO::DTO::Model::{
	Item_Kind::ModelItem_Kind as Item_Kind,
	Item_Model::ModelItem_Model as Item_Model,
};
