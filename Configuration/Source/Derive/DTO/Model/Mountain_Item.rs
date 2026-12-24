//! # Derive::DTO::Model::Mountain_Item: One mapped Mountain serde item with its Rust and wire names.
//!
//! ## Contract
//!
//! - `Struct`: One mapped Mountain serde item with its Rust and wire names.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Model`; the parent module owns the shared contract.

/// One mapped Mountain serde item with its Rust and wire names.
#[derive(Debug, Clone)]
pub struct Struct {
	/// `Struct` or `Enum`.
	pub Kind:Item_Kind,

	/// Declared Rust field names (skipped fields excluded).
	pub Rust_Fields:Vec<String>,

	/// Serialized wire field names.
	pub Wire_Fields:Vec<String>,

	/// Declared Rust variant names (skipped variants excluded).
	pub Rust_Variants:Vec<String>,

	/// Serialized wire variant names.
	pub Wire_Variants:Vec<String>,
}

use crate::Derive::DTO::Model::Item_Kind::Enum as Item_Kind;

use crate::Derive::DTO::Wire::Fields::Wire_Fields::Fn as Wire_Fields;

use crate::Derive::DTO::Wire::Fields::Rust_Fields::Fn as Rust_Fields;

use crate::Derive::DTO::Wire::Fields::Wire_Variants::Fn as Wire_Variants;

use crate::Derive::DTO::Wire::Fields::Rust_Variants::Fn as Rust_Variants;
