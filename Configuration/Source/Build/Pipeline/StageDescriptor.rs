//! # Build::Pipeline::StageDescriptor: One semantic build stage descriptor row:
//! the single authored table for every Stage accessor (ID, Label, Owner,
//! Command, Green, Red, Dependencies, Inputs, Outputs, Owner_Inputs). One row
//! per stage in declaration order; the accessors only read this table, so
//! adding a stage is one row plus one Stage variant.
//!
//! ## Contract
//!
//! - `Struct`: one semantic build stage descriptor row.
//! - `Descriptors::Const`: the single authored descriptor table in declaration
//!   order.
//!
//! ## Limits
//!
//! - Declaration and method children only; each child owns its contract.

/// One semantic build stage descriptor row: the single authored table for
/// every Stage accessor (ID, Label, Owner, Command, Green, Red, Dependencies,
/// Inputs, Outputs, Owner_Inputs). One row per stage in declaration order; the
/// accessors only read this table, so adding a stage is one row plus one
/// Stage variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {
	/// The stage this row describes.
	pub Stage: Stage,

	/// Stable kebab semantic identifier, also the checkpoint slot key.
	pub ID: &'static str,

	/// The human-readable stage label.
	pub Label: &'static str,

	/// The source owner that implements the stage.
	pub Owner: &'static str,

	/// The exact standalone command (or in-process owner call) for this stage.
	pub Command: &'static str,

	/// What a green result proves.
	pub Green: &'static str,

	/// What a red result names.
	pub Red: &'static str,

	/// The semantic stages that must run before this one.
	pub Dependencies: &'static [Stage],

	/// Declared root-relative input selectors for affected-stage selection.
	pub Inputs: &'static [&'static str],

	/// Declared root-relative output selectors for affected-stage selection.
	pub Outputs: &'static [&'static str],

	/// Source paths whose content forms the stage owner's semantic identity.
	pub Owner_Inputs: &'static [&'static str],
}

pub(crate) mod Descriptors;

use crate::Build::Pipeline::{
	Stage::Enum as Stage,
};
