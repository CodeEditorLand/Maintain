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

impl fmt::Display for Enum {
	fn fmt(&self, Form:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Enum::Write(Why) => write!(Form, "receipt unwritable: {Why}"),

			Enum::Read(Why) => write!(Form, "receipt unreadable: {Why}"),

			Enum::Schema(Found) => {
				write!(
					Form,
					"receipt declares `{Found}`, not `{}`",
					Schema::Const
				)
			},

			Enum::Tree(Why) => write!(Form, "tree unreadable: {Why}"),
		}
	}
}

use std::fmt;

use super::Enum;

use super::super::Schema;
