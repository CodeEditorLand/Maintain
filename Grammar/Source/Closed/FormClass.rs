//! # Grammar::Closed::FormClass: one class of closed forms
//!
//! ## Contract
//!
//! - `ClosedFormClass`: one class of closed forms: `Class("name" => "help",
//!   ...)`.
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Closed`; the parent module owns the shared contract.

pub(crate) mod Parse;

/// One class of closed forms: `Class("name" => "help", ...)`.
pub(crate) struct ClosedFormClass {
	/// The action name the class generates.
	pub(crate) Class: Ident,

	/// Each form name paired with its help text, in source order.
	pub(crate) Rows: Vec<(String, String)>,
}

use syn::Ident;
