//! # CodegenDTO::Generator::DTO::TypeScript::Member: map one serialized field
//!
//! ## Contract
//!
//! - `Fn(Field:&Field_Model) -> Type_Member`: map one serialized field to a
//!   typed interface member.

/// Map one serialized field to a typed interface member.
pub fn Fn(Field: &Field_Model) -> Type_Member {
	let Shape = match Field.Nullable {
		true => {
			Type_Model::Union(vec![
				super::Shape::Fn(&Field.Type),
				Type_Model::Named(String::from("null")),
			])
		},

		false => super::Shape::Fn(&Field.Type),
	};

	New_Type_Member(Type_Member_Body {
		Name: Field.Wire_Name.clone(),

		Type: Shape,

		Optional: Field.Optional,

		Readonly: false,

		Doc: None,

		Method: None,
	})
}

use Syntactic::TypeScript::Model::{
	Declare::Type_Member::{
		Body as Type_Member_Body,
		DeclareType_Member as Type_Member,
		New as New_Type_Member,
	},
	Type::TypeScriptModelEnum as Type_Model,
};
use ::DeriveDTO::DTO::Model::Field_Model::ModelField_Model as Field_Model;
