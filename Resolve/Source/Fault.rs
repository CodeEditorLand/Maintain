//! # Resolve::Fault: why a resolution could not be performed
//!
//! ## Contract
//!
//! - `ResolveFaultEnum`: why a resolution could not be performed: `Missing`, `Read` and
//!   `Schema`.
//! - `ImplDisplay`: the `Display` message for each fault.
//!
//! ## Limits
//!
//! - Carries a reason string; it never retries.
//!
//! Schema index: this file declares its children and owns `ResolveFaultEnum`.

pub mod ImplDisplay;

/// Why a resolution could not be performed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveFaultEnum {

	/// The fact file does not exist; carries the path.
	Missing(String),

	/// The fact file cannot be read or parsed; carries the cause.
	Read(String),

	/// The fact declares another schema; carries the declared value.
	Schema(String),
}
