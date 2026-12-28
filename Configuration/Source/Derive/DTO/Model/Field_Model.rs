//! # Derive::DTO::Model::Field_Model: One serialized struct field.
//!
//! ## Contract
//!
//! - `Struct`: One serialized struct field.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Model`; the parent module owns the shared
//!   contract.

/// One serialized struct field.
#[derive(Debug, Clone)]
pub struct Struct {

	/// The Rust field name.
	pub Rust_Name:String,

	/// The serialized wire name.
	pub Wire_Name:String,

	/// Deserialisation aliases (`#[serde(alias = "...")]`) that are accepted
	/// in addition to the canonical wire name.
	pub Aliases:Vec<String>,

	/// Whether the field is omitted when absent (`skip_serializing_if`).
	pub Optional:bool,

	/// Whether the field serializes as `null` when absent.
	pub Nullable:bool,

	/// Whether the field flattens another struct into this shape.
	pub Flatten:bool,

	/// The resolved TypeScript shape of the field value.
	pub Type:Ts_Shape,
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

use crate::Derive::DTO::Model::Ts_Shape::Enum as Ts_Shape;
