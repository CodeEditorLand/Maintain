//! # Verify::Fault: what stopped a comparison from being a measurement
//!
//! ## Contract
//!
//! - `VerifyFaultEnum`: the two ways a comparison fails: `Missing(String)` for an absent
//!   root and `Read(String)` for a failed read.
//! - `ImplDisplay`: the `Display` message for each fault.
//!
//! ## Limits
//!
//! - Carries a reason string; it never retries.
//!
//! Schema index: this file declares its children and owns `VerifyFaultEnum`.

pub mod ImplDisplay;

/// What stopped a comparison from being a measurement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyFaultEnum {

	/// A root that does not exist, so there is nothing to compare.
	Missing(String),

	/// A read that failed; the comparison would be partial.
	Read(String),
}
