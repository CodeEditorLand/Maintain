//! # Verify::Fn: compare two trees and report the first divergences
//!
//! ## Contract
//!
//! - `Fn(A, B) -> Result<Replay::Report::ReplayReportRow,
//!   Fault::VerifyFaultEnum>`: compares two trees through `Replay::Fn`.
//! - Refuses an absent root as `Fault::VerifyFaultEnum::Missing` and a read
//!   failure as `Fault::VerifyFaultEnum::Read`.
//!
//! ## Limits
//!
//! - Does not write anything.

/// Compare two trees and report the first divergences.
///
/// # Errors
///
/// Returns `Fault::VerifyFaultEnum::Missing` when either root is not a
/// directory, and `Fault::VerifyFaultEnum::Read` when a directory or file
/// cannot be read.
pub fn Fn(
	A: &Path,

	B: &Path,
) -> Result<Replay::Report::ReplayReportRow, Fault::VerifyFaultEnum> {
	Replay::Fn::Fn(A, B)
}

use std::path::Path;

use super::{Fault, Replay};
