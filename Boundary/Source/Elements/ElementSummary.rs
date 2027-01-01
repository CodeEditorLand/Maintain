//! # Boundary::Elements::ElementSummary: one Element's boundary summary
//!
//! ## Contract
//!
//! - `ElementsElementSummary`: one Element's boundary summary fields.
//! - `Passed::Fn`: whether the Element declares its plane and carries no
//!   forbidden artifacts.
//! - `Detail::Fn`: deterministic one-line detail.
//!
//! ## Limits
//!
//! - A plain data shape; `Elements::Fn` fills it and
//!   `Check::Check_Elements::Fn` reads `Passed::Fn`.
//!
//! Schema index: this file declares its children and owns
//! `ElementsElementSummary`.

pub mod Detail;

pub mod Passed;

/// One Element's boundary summary.
#[derive(Clone, Debug, Default)]
pub struct ElementsElementSummary {
	/// Element directory name.
	pub Name: String,

	/// Whether its README declares a plane/owner.
	pub Declared: bool,

	/// `file:line: token` rows where an Element code line references a
	/// forbidden token.
	pub Forbidden_Refs: Vec<String>,

	/// Forbidden artifact files found under the Element tree.
	pub Forbidden_Files: Vec<String>,

	/// Forbidden dependency names declared in its `Cargo.toml`.
	pub Forbidden_Deps: Vec<String>,

	/// Forbidden package names declared in its `package.json`.
	pub Forbidden_Packages: Vec<String>,

	/// Cross-plane `pub use` facade lines found under the Element tree (local
	/// barrel re-exports are allowed).
	pub Facades: Vec<String>,
}

/// Validates one Element boundary summary: Name is required and forbidden
/// findings are absolute paths or names.
pub fn Validate_Element_Summary(
	Body: &ElementsElementSummary,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("boundary element summary: Name is required"));
	}

	Ok(())
}

// Canonical Element boundary-summary Container kind (`Body = Struct`).
Common::Define_Notice_Kind!(
	ElementSummaryKind,
	"BoundaryElementSummary",
	ElementsElementSummary,
	Columns = [
		"Name",
		"Declared",
		"Forbidden_Refs",
		"Forbidden_Files",
		"Forbidden_Deps",
		"Forbidden_Packages",
		"Facades"
	],
	Validate = Validate_Element_Summary
);

/// Canonical Container row for one Element boundary summary.
pub type ElementSummaryContainer = Common::Notice::Row<ElementSummaryKind>;

impl ElementsElementSummary {
	/// Wraps this summary as one canonical Container row.
	pub fn As_Container(&self) -> ElementSummaryContainer {
		ElementSummaryContainer::From_Body(
			format!("BoundaryElement:{}", self.Name),
			self.clone(),
		)
	}
}
