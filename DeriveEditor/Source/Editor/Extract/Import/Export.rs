//! # DeriveEditor::Editor::Extract::Import::Export: the exported types of one module
//!
//! ## Contract
//!
//! - `Struct`: the exported class and enum names a module declares or exports
//!   by name, the class or enum name its default export stands for, the named
//!   re-exports it forwards, and the specifiers it re-exports wholesale.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Import`; the parent module owns the
//!   shared contract.

/// The exported types of one module.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Struct {
	/// The class and enum names this module exports by name.
	pub Class:Vec<String>,

	/// The class or enum name this module exports as default, when the default
	/// export names one.
	pub Default:Option<String>,

	/// Named re-exports in source order.
	pub Named:Vec<Reexport>,

	/// The specifiers of `export * from '...'` declarations in source order.
	pub All:Vec<String>,
}

use crate::Editor::Extract::Import::Reexport::Struct as Reexport;
