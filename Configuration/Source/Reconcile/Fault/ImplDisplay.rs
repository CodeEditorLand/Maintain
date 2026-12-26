//! # Reconcile::Fault::ImplDisplay: display one reconciliation fault
//!
//! ## Contract
//!
//! - `impl Display for Enum`: formats each fault as `plan unusable`, `receipt
//!   unusable` or `variant mismatch`.
//!
//! ## Limits
//!
//! - Formats only; carries no context beyond the stored reason.

impl fmt::Display for Enum {

	fn fmt(&self, Form:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Enum::Plan(Why) => write!(Form, "plan unusable: {Why}"),

			Enum::Receipt(Why) => write!(Form, "receipt unusable: {Why}"),

			Enum::Variant(Why) => write!(Form, "variant mismatch: {Why}"),
		}
	}
}

use std::fmt;

use super::Enum;
