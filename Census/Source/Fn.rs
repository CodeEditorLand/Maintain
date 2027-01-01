//! # Census::Fn: count the Rust tree below a root
//!
//! ## Contract
//!
//! - `Fn(Root:&Path) -> Result<Report::CensusReportRow, String>`: walks `Root` and
//!   counts Rust files, lines, tests, panic-prone tokens, raw capability
//!   attributes and Element assembly declarations.
//! - Refuses a missing root or an unreadable directory (mechanism: `Guard` and
//!   `Result` from `fs::read_dir`).
//!
//! ## Limits
//!
//! - Does not parse Rust: every count is a textual match.
//! - Does not write anything.

/// Count the Rust tree below `Root`.
///
/// # Errors
///
/// Returns `Err` when `Root` does not exist or a directory below it cannot
/// be read.
pub fn Fn(Root: &Path) -> Result<CensusReportRow, String> {

	M!(Guard(
		Root.exists(),

		format!("census root `{}` does not exist", Root.display())
	));

	let mut Out = CensusReportRow::default();

	super::Walk::Fn(Root, &mut Out)?;

	Ok(Out)
}

use std::path::Path;

use super::Report::CensusReportRow;
