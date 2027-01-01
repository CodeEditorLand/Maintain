//! # Grammar::Template::TemplateDecl: one `Template!` declaration
//!
//! ## Contract
//!
//! - `TemplateTemplateDecl`: one `Template!` declaration: the calling crate's
//!   model and renderer paths.
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Template`; the parent module owns the shared
//!   contract.

pub(crate) mod Parse;

/// One `Template!` declaration: the calling crate's model and renderer paths.
pub(crate) struct TemplateTemplateDecl {
	/// The model type the generated `Render` takes by reference.
	pub(crate) Model: syn::Path,

	/// The renderer function each Element module calls.
	pub(crate) Render: syn::Path,
}
