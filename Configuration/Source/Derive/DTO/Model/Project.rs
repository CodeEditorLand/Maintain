//! # Derive::DTO::Model::Project: The derived Common DTO project.
//!
//! ## Contract
//!
//! - `Struct`: The derived Common DTO project.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Model`; the parent module owns the shared contract.

/// The derived Common DTO project.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Families in manifest order.
	pub Families:Vec<Family_Model>,

	/// The Mountain classification.
	pub Classification:Classification,
}

use crate::Derive::DTO::Manifest::Classification::Struct as Classification;

use crate::Derive::DTO::Model::Family_Model::Struct as Family_Model;
