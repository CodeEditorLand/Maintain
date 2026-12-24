//! # Plan::Fault::ImplDisplay: display one plan fault
//!
//! ## Contract
//!
//! - `impl Display for Enum`: formats each fault as `plan unwritable`,
//!   `plan unreadable` or `plan declares ...`.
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
			Enum::Write(Why) => write!(Form, "plan unwritable: {Why}"),

			Enum::Read(Why) => write!(Form, "plan unreadable: {Why}"),

			Enum::Schema(Found) => {
				write!(Form, "plan declares `{Found}`, not `{}`", Schema::Const)
			},
		}
	}
}
