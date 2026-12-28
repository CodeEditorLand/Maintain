//! # Codegen::Generator::Services::Record::Derived: the derivation of a row with no single upstream interface
//!
//! ## Contract
//!
//! - `Struct`: the fact rows a derived row comes from and why the shape is
//!   authored rather than a direct subset.

/// The derivation of a row with no single upstream interface.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Struct {

	/// The fact rows the shape is derived from.
	pub From:Vec<FactRef>,

	/// Why the shape is authored rather than a direct subset.
	pub Why:String,
}

use super::FactRef::Struct as FactRef;
