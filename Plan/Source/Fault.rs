//! # Plan::Fault: why a plan could not be written or read
//!
//! ## Contract
//!
//! - `PlanFaultEnum`: why a plan could not be written or read: `Write`, `Read` and
//!   `Schema`.
//! - `ImplDisplay`: the `Display` message for each fault.
//!
//! ## Limits
//!
//! - Carries a reason string; it never retries.
//!
//! Schema index: this file declares its children and owns `PlanFaultEnum`.

pub mod ImplDisplay;

/// Why a plan could not be written or read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanFaultEnum {

	/// The plan could not be serialised or written.
	Write(String),

	/// The plan could not be read or parsed.
	Read(String),

	/// The plan declared a schema other than `Schema::Const`.
	Schema(String),
}
