//! # Verify::Fault::ImplDisplay: display one comparison fault
//!
//! ## Contract
//!
//! - `impl Display for Enum`: formats each fault as `tree absent` or `read
//!   failed`.
//!
//! ## Limits
//!
//! - Formats only; carries no context beyond the stored reason.

impl fmt::Display for VerifyFaultEnum {

	fn fmt(&self, Form:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			VerifyFaultEnum::Missing(At) => write!(Form, "tree absent: `{At}`"),

			VerifyFaultEnum::Read(Why) => write!(Form, "read failed: {Why}"),
		}
	}
}

use std::fmt;

use super::VerifyFaultEnum;
