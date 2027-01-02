//! # Build::Pipeline::StageRow: Typed Container body row for one semantic build
//! stage descriptor.
//!
//! ## Contract
//!
//! - `Struct`: typed Container body row for one semantic stage descriptor.
//! - `BuildStageKind`: Container kind defined by `Common::Define_Notice_Kind!`
//!   over `Struct`.
//!
//! ## Limits
//!
//! - Declaration and method children only; each child owns its contract.

/// Typed Container body row for one semantic build stage descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Stable kebab semantic identifier.
	pub ID: String,

	/// Human-readable stage label.
	pub Label: String,

	/// Source owner that implements the stage.
	pub Owner: String,

	/// Exact standalone command or in-process owner call.
	pub Command: String,

	/// What a green result proves.
	pub Green: String,

	/// What a red result names.
	pub Red: String,

	/// One-based position in the semantic stage declaration order.
	pub Order: u8,

	/// Semantic stages that must run before this stage.
	pub Dependencies: Vec<String>,

	/// Declared root-relative input selectors.
	pub Inputs: Vec<String>,

	/// Declared root-relative output selectors.
	pub Outputs: Vec<String>,

	/// Source paths forming the stage owner's semantic identity.
	pub Owner_Inputs: Vec<String>,

	/// Readable semantic generator identity.
	pub Generator: String,
}

Common::Define_Notice_Kind!(BuildStageKind, "BuildStage", Struct);
