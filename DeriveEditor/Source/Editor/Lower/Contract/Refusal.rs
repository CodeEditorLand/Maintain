//! # DeriveEditor::Editor::Lower::Contract::Refusal: Why one construct was not lowered.
//!
//! ## Contract
//!
//! - `Struct`: Why one construct was not lowered.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Contract`; the parent module owns the
//!   shared contract.

/// Why one construct was not lowered.
///
/// A refusal is data, not a panic: the producer records the reason on the
/// member and keeps going, so one unsupported member does not cost the
/// whole projection.
#[derive(Debug, Clone)]
pub struct Struct {
	/// What could not be expressed, in the reader's terms.
	pub Reason:String,
}

#[path = "Refusal/ImplDisplay.rs"]
pub mod ImplDisplay;

#[path = "Refusal/New.rs"]
pub mod New;
