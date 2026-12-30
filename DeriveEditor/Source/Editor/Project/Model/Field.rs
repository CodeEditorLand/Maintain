//! # DeriveEditor::Editor::Project::Model::Field: One owned field.
//!
//! ## Contract
//!
//! - `Struct`: One owned field.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Model`; the parent module owns the
//!   shared contract.

/// One owned field.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Struct {
	/// The field name, in upstream spelling.
	pub Name:String,

	/// The projected type, resolved by `Extract`, never guessed by the
	/// consumer.
	pub Type:String,

	/// Whether the field comes from a superclass.
	///
	/// A subclass's state is flattened into one struct, base fields first,
	/// because that is the order `super(..)` assigns them. The flag is what
	/// lets a reader tell inherited state from declared state without
	/// consulting the base.
	#[serde(default)]
	pub Inherited:bool,
}

use serde::{Deserialize, Serialize};

use crate::Editor::Project::Model::Type::Struct as Type;
