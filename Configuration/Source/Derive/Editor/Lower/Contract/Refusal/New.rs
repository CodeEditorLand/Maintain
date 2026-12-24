//! # Derive::Editor::Lower::Contract::Refusal::New: Name one refusal.
//!
//! ## Contract
//!
//! - `Method `New``: Name one refusal.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Contract::Refusal`; the parent module owns the shared contract.

use crate::Derive::Editor::Lower::Contract::Refusal::Struct;

impl Struct {
	/// Name one refusal.
	pub fn New(Reason:impl Into<String>) -> Self {
		Self { Reason:Reason.into() }
	}
}
