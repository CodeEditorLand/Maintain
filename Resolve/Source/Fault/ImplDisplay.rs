//! # Resolve::Fault::ImplDisplay: display one resolution fault
//!
//! ## Contract
//!
//! - `impl Display for Enum`: formats each fault as `fact absent`, `fact
//!   unreadable` or `fact declares ...`.
//!
//! ## Limits
//!
//! - Formats only; carries no context beyond the stored reason.

impl fmt::Display for ResolveFaultEnum {
	fn fmt(&self, Form: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			ResolveFaultEnum::Missing(At) => {
				write!(Form, "fact absent: `{At}`")
			},

			ResolveFaultEnum::Read(Why) => {
				write!(Form, "fact unreadable: {Why}")
			},

			ResolveFaultEnum::Schema(Found) => {
				write!(Form, "fact declares `{Found}`, not `{}`", Schema::Const)
			},
		}
	}
}

use std::fmt;

use super::{super::Schema, ResolveFaultEnum};
