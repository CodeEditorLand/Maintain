//! # DeriveEditor::Editor::Extract::Import::Reexport: one named re-export of a module.
//!
//! ## Contract
//!
//! - `Struct`: the exported name, the local or target name it stands for, and
//!   the specifier it comes from (`None` for a local `export { Name }`).
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Import`; the parent module owns the
//!   shared contract.

/// One named re-export of a module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// The name this module exports.
	pub Exported:String,

	/// The name in the target module, or in this module when `From` is `None`.
	pub Local:String,

	/// The specifier re-exported from, or `None` for a local named export.
	pub From:Option<String>,
}
