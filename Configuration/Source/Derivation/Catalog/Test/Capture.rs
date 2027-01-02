//! # Derivation::Catalog::Test::Capture: push one emitted stage record into CAPTURED
//!
//! ## Contract
//!
//! - `Fn(Record: &Hosted::Stage::Record)`: the stage sink that captures emitted records for assertions.
//!
//! ## Limits
//!
//! - Test-only sink.

pub(super) fn Fn(Record: &Hosted::Stage::Record) {
	CAPTURED
		.lock()
		.unwrap_or_else(|Each| Each.into_inner())
		.push(Record.clone());
}

use super::Captured::CAPTURED;
