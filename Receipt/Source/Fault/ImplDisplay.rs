//! # Receipt::Fault::ImplDisplay: display one receipt fault
//!
//! ## Contract
//!
//! - `impl Display for Enum`: formats each fault as `receipt unwritable`,
//!   `receipt unreadable`, `receipt declares ...` or `tree unreadable`.
//!
//! ## Limits
//!
//! - Formats only; carries no context beyond the stored reason.

impl fmt::Display for ReceiptFaultEnum {
	fn fmt(&self, Form: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			ReceiptFaultEnum::Write(Why) => {
				write!(Form, "receipt unwritable: {Why}")
			},

			ReceiptFaultEnum::Read(Why) => {
				write!(Form, "receipt unreadable: {Why}")
			},

			ReceiptFaultEnum::Schema(Found) => {
				write!(
					Form,
					"receipt declares `{Found}`, not `{}`",
					Schema::Const
				)
			},

			ReceiptFaultEnum::Tree(Why) => {
				write!(Form, "tree unreadable: {Why}")
			},
		}
	}
}

use std::fmt;

use super::{super::Schema, ReceiptFaultEnum};
