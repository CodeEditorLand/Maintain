//! # CodegenContract::Generator::DTO::TypeScript::Member: map one serialized field
//!
//! ## Contract
//!
//! - `Fn(Field:&Field_Model) -> Type_Member`: map one serialized field to a
//!   typed interface member.

/// Map one serialized field to a typed interface member.
pub fn Fn(Field:&Field_Model) -> Type_Member {
	let Shape = match Field.Nullable {
		true => {
			Type_Model::Union(vec![
				super::Shape::Fn(&Field.Type),
				Type_Model::Named(String::from("null")),
			])
		},

		false => super::Shape::Fn(&Field.Type),
	};

	Type_Member {
		Name:Field.Wire_Name.clone(),

		Type:Shape,

		Optional:Field.Optional,
	}
}

use Syntactic::TypeScript::Model::{
	Declare::Type_Member::Struct as Type_Member,
	Type::Enum as Type_Model,
};
use ::DeriveDTO::DTO::Model::Field_Model::Struct as Field_Model;
