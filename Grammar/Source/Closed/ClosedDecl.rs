//! # Grammar::Closed::ClosedDecl: one `Closed_Forms!` declaration
//!
//! ## Contract
//!
//! - `ClosedClosedDecl`: one `Closed_Forms!` declaration: every class, in
//!   source order.
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Closed`; the parent module owns the shared contract.

pub(crate) mod Parse;

/// One `Closed_Forms!` declaration: every class, in source order.
pub(crate) struct ClosedClosedDecl {
	/// The declared classes, in source order.
	pub(crate) Forms: Vec<FormClass>,
}

use super::FormClass::ClosedFormClass as FormClass;
