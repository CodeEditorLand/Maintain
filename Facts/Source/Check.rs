//! # Facts::Check: Maintain adapter over the shared `Generator::Facts::Check`
//!
//! ## Contract
//!
//! - `Fn(Root, Deep) -> Report`, `Invalidate()` and `Store_Digest(Root)`
//!   delegate to the single freshness owner `Generator::Facts::Check`.

/// One freshness report (shared type).
pub type Report = ::Generator::Facts::Check::Report;

/// Drop the process-local freshness memo.
pub fn Invalidate() { ::Generator::Facts::Check::Invalidate() }

/// Semantic digest of the store state the freshness check reads.
pub fn Store_Digest(Root: &Path) -> String {

	::Generator::Facts::Check::Store_Digest(Root)
}

/// Read-only freshness check of the generated fact tree.
pub fn Fn(Root: &Path, Deep: bool) -> Report {

	::Generator::Facts::Check::Fn(Root, Deep)
}

use std::path::Path;
