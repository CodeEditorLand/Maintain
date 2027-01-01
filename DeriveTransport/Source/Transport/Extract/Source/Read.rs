//! # DeriveTransport::Transport::Extract::Source::Read: Read one file relative to the Land root.
//!
//! ## Contract
//!
//! - `Fn`: read one file relative to the Land root.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Extract::Source`; the parent
//!   module owns the shared contract.

/// Read one file relative to the Land root.
pub fn Fn(LandRoot: &Path, Relative: &str) -> ErrorResultType<String> {
	std::fs::read_to_string(&LandRoot.join(Relative)).map_err(|Why| {
		RuntimeErrorEnum::Manifest(format!(
			"transport: cannot read `{Relative}`: {Why}"
		))
	})
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
