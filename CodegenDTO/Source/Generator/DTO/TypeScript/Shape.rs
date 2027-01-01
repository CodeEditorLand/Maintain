//! # CodegenDTO::Generator::DTO::TypeScript::Shape: map one resolved DTO shape
//!
//! ## Contract
//!
//! - `Fn(Shape:&Ts_Shape) -> Type_Model`: map one resolved DTO shape to the
//!   typed TypeScript model.

/// Map one resolved DTO shape to the typed TypeScript model.
pub fn Fn(Shape:&Ts_Shape) -> Type_Model {

	match Shape {
		Ts_Shape::String => Type_Model::Named(String::from("string")),

		Ts_Shape::Number => Type_Model::Named(String::from("number")),

		Ts_Shape::Bool => Type_Model::Named(String::from("boolean")),

		Ts_Shape::Unknown => Type_Model::Named(String::from("unknown")),

		Ts_Shape::Null => Type_Model::Named(String::from("null")),

		Ts_Shape::Array(Inner) => Type_Model::Array(Box::new(Fn(Inner))),

		Ts_Shape::Tuple(Items) => {
			Type_Model::Tuple(Items.iter().map(Fn).collect())
		},

		Ts_Shape::Record(Inner) => {
			Type_Model::Generic(
				String::from("Record"),

				vec![Type_Model::Named(String::from("string")), Fn(Inner)],
			)
		},

		Ts_Shape::Named { Name, .. } => Type_Model::Named(Name.clone()),

		Ts_Shape::Union(Items) => {
			Type_Model::Union(Items.iter().map(Fn).collect())
		},

		Ts_Shape::Nullable(Inner) => {
			Type_Model::Union(vec![
				Fn(Inner),

				Type_Model::Named(String::from("null")),
			])
		},
	}
}

use Syntactic::TypeScript::Model::Type::TypeScriptModelEnum as Type_Model;

use ::DeriveDTO::DTO::Model::Ts_Shape::ModelTs_Shape as Ts_Shape;
