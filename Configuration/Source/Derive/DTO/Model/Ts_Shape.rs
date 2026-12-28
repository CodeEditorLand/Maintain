//! # Derive::DTO::Model::Ts_Shape: The TypeScript shape of one resolved Rust type.
//!
//! ## Contract
//!
//! - `Enum`: The TypeScript shape of one resolved Rust type.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Model`; the parent module owns the shared
//!   contract.

/// The TypeScript shape of one resolved Rust type.
#[derive(Debug, Clone)]
pub enum Enum {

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
	Array(Box<Enum>),

	/// `[A, B]`.
	Tuple(Vec<Enum>),

	/// `Record<string, T>`.
	Record(Box<Enum>),

	/// A named DTO item in a family.
	Named {
		/// Owning family.
		Family:String,

		/// Generated TypeScript name.
		Name:String,
	},

	/// `A | B`.
	Union(Vec<Enum>),

	/// `T | null`.
	Nullable(Box<Enum>),
}

use crate::Derive::DTO::Manifest::Family::Struct as Family;
