//! # Receipt::Fault: why a receipt could not be written or read
//!
//! ## Contract
//!
//! - `ReceiptFaultEnum`: why a receipt could not be written or read: `Write`, `Read`,
//!   `Schema` and `Tree`.
//! - `ImplDisplay`: the `Display` message for each fault.
//!
//! ## Limits
//!
//! - Carries a reason string; it never retries.
//!
//! Schema index: this file declares its children and owns `ReceiptFaultEnum`.

pub mod ImplDisplay;

/// Why a receipt could not be written or read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReceiptFaultEnum {

	/// The receipt could not be written.
	Write(String),

	/// The receipt could not be read or parsed.
	Read(String),

	/// The receipt declared a different schema.
	Schema(String),

	/// The tree or facts could not be read.
	Tree(String),
}
