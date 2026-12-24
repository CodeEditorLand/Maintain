//! # Derive::DTO::Model::Family_Model: One derived Common DTO family.
//!
//! ## Contract
//!
//! - `Struct`: One derived Common DTO family.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Model`; the parent module owns the shared contract.

use crate::Derive::DTO::Manifest::Outputs::Struct as Outputs;

use crate::Derive::DTO::Model::Item_Model::Struct as Item_Model;

/// One derived Common DTO family.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Family module name.
	pub Name:String,

	/// The Sky and Mountain output paths.
	pub Outputs:Outputs,

	/// The family items in declaration order.
	pub Items:Vec<Item_Model>,

	/// Cross-family TypeScript imports: `(family, name)`.
	pub Imports:Vec<(String, String)>,
}
