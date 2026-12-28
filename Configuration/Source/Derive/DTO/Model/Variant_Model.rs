//! # Derive::DTO::Model::Variant_Model: One enum variant.
//!
//! ## Contract
//!
//! - `Struct`: One enum variant.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Model`; the parent module owns the shared
//!   contract.

/// One enum variant.
#[derive(Debug, Clone)]
pub struct Struct {

	/// The Rust variant name.
	pub Rust_Name:String,

	/// The serialized wire name.
	pub Wire_Name:String,

	/// Deserialisation aliases (`#[serde(alias = "...")]`) accepted in
	/// addition to the canonical wire name.
	pub Aliases:Vec<String>,

	/// The payload shape of a data-carrying variant.
	pub Payload:Option<Ts_Shape>,
}

use crate::Derive::DTO::Model::Ts_Shape::Enum as Ts_Shape;
