//! # Resolve::Fault::ImplDisplay: display one resolution fault
//!
//! ## Contract
//!
//! - `impl Display for Enum`: formats each fault as `fact absent`,
//!   `fact unreadable` or `fact declares ...`.
//!
//! ## Limits
//!
//! - Formats only; carries no context beyond the stored reason.

use std::fmt;

use super::Enum;

use super::super::Schema;

impl fmt::Display for Enum {
	fn fmt(&self, Form:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Enum::Missing(At) => write!(Form, "fact absent: `{At}`"),

			Enum::Read(Why) => write!(Form, "fact unreadable: {Why}"),

			Enum::Schema(Found) => {
				write!(Form, "fact declares `{Found}`, not `{}`", Schema::Const)
			},
		}
	}
}
