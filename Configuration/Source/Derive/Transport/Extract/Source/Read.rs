//! # Derive::Transport::Extract::Source::Read: Read one file relative to the Land root.
//!
//! ## Contract
//!
//! - `Fn`: read one file relative to the Land root.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Extract::Source`; the parent module owns
//!   the shared contract.

use std::path::Path;

use crate::Runtime::Error::{Enum, Result::Type};

/// Read one file relative to the Land root.
pub(crate) fn Fn(LandRoot:&Path, Relative:&str) -> Type<String> {
	let Path = LandRoot.join(Relative);

	std::fs::read_to_string(&Path).map_err(|Why| {
		Enum::Manifest(format!("transport: cannot read `{Relative}`: {Why}"))
	})
}
