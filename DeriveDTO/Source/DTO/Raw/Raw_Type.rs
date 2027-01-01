//! # DeriveDTO::DTO::Raw::Raw_Type: A Rust type reduced to the shapes the generator maps.
//!
//! ## Contract
//!
//! - `RawRaw_Type`: A Rust type reduced to the shapes the generator maps.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Raw`; the parent module owns the shared
//!   contract.

/// A Rust type reduced to the shapes the generator maps.
#[derive(Debug, Clone)]
pub enum RawRaw_Type {

	/// A path with its generic type arguments.
	Path(Vec<String>, Vec<RawRaw_Type>),

	/// A tuple.
	Tuple(Vec<RawRaw_Type>),

	/// A reference.
	Ref(Box<RawRaw_Type>),

	/// A slice.
	Slice(Box<RawRaw_Type>),

	/// An array.
	Array(Box<RawRaw_Type>),

	/// An unsupported type.
	Other,
}

use std::path::Path;
