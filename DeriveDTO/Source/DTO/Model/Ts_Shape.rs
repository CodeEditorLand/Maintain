//! # DeriveDTO::DTO::Model::Ts_Shape: The TypeScript shape of one resolved Rust type.
//!
//! ## Contract
//!
//! - `ModelTs_Shape`: The TypeScript shape of one resolved Rust type.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Model`; the parent module owns the shared
//!   contract.

/// The TypeScript shape of one resolved Rust type.
#[derive(Debug, Clone)]
pub enum ModelTs_Shape {
	/// `string`.
	String,

	/// `number`.
	Number,

	/// `boolean`.
	Bool,

	/// `unknown`.
	Unknown,

	/// `null`.
	Null,

	/// `T[]`.
	Array(Box<ModelTs_Shape>),

	/// `[A, B]`.
	Tuple(Vec<ModelTs_Shape>),

	/// `Record<string, T>`.
	Record(Box<ModelTs_Shape>),

	/// A named DTO item in a family.
	Named {
		/// Owning family.
		Family: String,

		/// Generated TypeScript name.
		Name: String,
	},

	/// `A | B`.
	Union(Vec<ModelTs_Shape>),

	/// `T | null`.
	Nullable(Box<ModelTs_Shape>),
}

use crate::DTO::Manifest::Family::ManifestFamilyRow as Family;
