//! # Gate::Check::Surface::Internal::Structural_Integrity_Check: parse every first-party source and refuse structural damage
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> Result<(), String>`: parse every first-party Rust and
//!   TypeScript/JavaScript source under the discovered `Source` and
//!   `Configuration/Source` roots through `Format::Integrity::Scan::Files::Fn`
//!   and refuse truncated files, unterminated strings/templates/comments,
//!   unexpected EOF and suspicious appended closing-token tails.
//! - `MUST` be read-only and report every failing file; `MUST NOT` repair or
//!   append closing tokens.
//!
//! ## Limits
//!
//! - Delegates parser checks and the bounded closing-tail heuristic to
//!   `Format::Integrity`; test trees outside the discovered source roots are
//!   covered by the Format preflight on its target walk.
//! - Registration decision: the check is a bounded `Gate::Checks` row (plus
//!   the Format preflight), not a `Registry::Validators` row; adding a
//!   validator row would require a VerificationMatrix authored row and
//!   Maintain/Test anchors outside the Format/Gate owner change, so that
//!   migration is a recorded follow-up rather than a duplicate check here.
//! - One leaf of `Gate::Check::Surface::Internal`; the parent module owns the
//!   shared contract.

/// Parse every first-party Rust and TypeScript/JavaScript source and refuse
/// structural damage.
///
/// # Errors
///
/// Returns the joined structural errors for every file that fails its parser-
/// backed check.
pub fn Fn(LandRoot: &Path) -> Result<(), String> {
	::Format::Integrity::Scan::Files::Fn(LandRoot)
}

use std::path::Path;
