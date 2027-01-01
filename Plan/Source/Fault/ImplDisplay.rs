//! # Plan::Fault::ImplDisplay: display one plan fault
//!
//! ## Contract
//!
//! - `impl Display for Enum`: formats each fault as `plan unwritable`, `plan
//!   unreadable` or `plan declares ...`.
//!
//! ## Limits
//!
//! - Formats only; carries no context beyond the stored reason.

impl fmt::Display for PlanFaultEnum {
	fn fmt(&self, Form: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			PlanFaultEnum::Write(Why) => write!(Form, "plan unwritable: {Why}"),

			PlanFaultEnum::Read(Why) => write!(Form, "plan unreadable: {Why}"),

			PlanFaultEnum::Schema(Found) => {
				write!(Form, "plan declares `{Found}`, not `{}`", Schema::Const)
			},
		}
	}
}

use std::fmt;

use super::{super::Schema, PlanFaultEnum};
