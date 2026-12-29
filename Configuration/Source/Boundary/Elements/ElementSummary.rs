//! # Boundary::Elements::ElementSummary: one Element's boundary summary
//!
//! ## Contract
//!
//! - `Struct`: one Element's boundary summary fields.
//! - `Passed::Fn`: whether the Element declares its plane and carries no
//!   forbidden artifacts.
//! - `Detail::Fn`: deterministic one-line detail.
//!
//! ## Limits
//!
//! - A plain data shape; `Elements::Fn` fills it and
//!   `Check::Check_Elements::Fn` reads `Passed::Fn`.
//!
//! Schema index: this file declares its children and owns `Struct`.

pub mod Detail;

pub mod Passed;

/// One Element's boundary summary.
#[derive(Clone, Debug, Default)]
pub struct Struct {
	/// Element directory name.
	pub Name:String,

	/// Whether its README declares a plane/owner.
	pub Declared:bool,

	/// `file:line: token` rows where an Element code line references a
	/// forbidden token.
	pub Forbidden_Refs:Vec<String>,

	/// Forbidden artifact files found under the Element tree.
	pub Forbidden_Files:Vec<String>,

	/// Forbidden dependency names declared in its `Cargo.toml`.
	pub Forbidden_Deps:Vec<String>,

	/// Forbidden package names declared in its `package.json`.
	pub Forbidden_Packages:Vec<String>,

	/// `pub use` facade lines found under the Element tree.
	pub Facades:Vec<String>,

	/// Typed emit-state violations under the Element's generated tree
	/// (`Configuration/Generated/Water` for Mountain): recorded rows and files
	/// on disk disagree or the tree has no recorded emit state.
	pub Manifests:Vec<String>,
}
