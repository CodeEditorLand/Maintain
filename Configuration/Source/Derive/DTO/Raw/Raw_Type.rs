//! # Derive::DTO::Raw::Raw_Type: A Rust type reduced to the shapes the generator maps.
//!
//! ## Contract
//!
//! - `Enum`: A Rust type reduced to the shapes the generator maps.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Raw`; the parent module owns the shared
//!   contract.

/// A Rust type reduced to the shapes the generator maps.
#[derive(Debug, Clone)]
pub(crate) enum Enum {

	/// A path with its generic type arguments.
	Path(Vec<String>, Vec<Enum>),

	/// A tuple.
	Tuple(Vec<Enum>),

	/// A reference.
	Ref(Box<Enum>),

	/// A slice.
	Slice(Box<Enum>),

	/// An array.
	Array(Box<Enum>),

	/// An unsupported type.
	Other,
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};
