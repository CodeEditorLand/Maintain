//! # Verify::Fn: compare two trees and report the first divergences
//!
//! ## Contract
//!
//! - `Fn(A, B) -> Result<Replay::Report::Struct, Fault::Enum>`: compares two
//!   trees through `Replay::Fn`.
//! - Refuses an absent root as `Fault::Enum::Missing` and a read failure as
//!   `Fault::Enum::Read`.
//!
//! ## Limits
//!
//! - Does not write anything.

/// Compare two trees and report the first divergences.
///
/// # Errors
///
/// Returns `Fault::Enum::Missing` when either root is not a directory, and
/// `Fault::Enum::Read` when a directory or file cannot be read.
pub fn Fn(
	A: &Path,
	B: &Path,
) -> Result<Replay::Report::ReplayReportRow, Fault::VerifyFaultEnum> {
	Replay::Fn::Fn(A, B)
}

use std::path::Path;

use super::{Fault, Replay};
