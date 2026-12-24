//! # Derive::DTO::Model::Item_Model: One derived Common DTO item.
//!
//! ## Contract
//!
//! - `Struct`: One derived Common DTO item.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Model`; the parent module owns the shared contract.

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

use crate::Derive::DTO::Model::Variant_Model::Struct as Variant_Model;

use crate::Derive::DTO::Model::Item_Kind::Enum as Item_Kind;

/// One derived Common DTO item.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Owning family.
	pub Family:String,

	/// Qualified path relative to the family DTO root.
	pub Key:String,

	/// Generated TypeScript declaration name.
	pub Name:String,

	/// Struct or enum.
	pub Kind:Item_Kind,

	/// Serialized fields, flatten expanded.
	pub Fields:Vec<Field_Model>,

	/// Enum variants.
	pub Variants:Vec<Variant_Model>,

	/// The inner shape of a `#[serde(transparent)]` wrapper.
	pub Inner:Option<Ts_Shape>,

	/// Whether the enum carries an internal serde tag.
	pub Tagged:bool,
}
