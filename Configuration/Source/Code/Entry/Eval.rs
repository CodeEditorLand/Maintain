//! # Code::Entry::Eval: evaluate one code-mode line against the store
//!
//! ## Contract
//!
//! - `Fn(Store:&Path, Line:&str, Watched:&mut usize) -> Result<(), String>`:
//!   split `Line` on top-level `;` and evaluate each segment against the store.
//!
//! ## Limits
//!
//! - One leaf of `Code::Entry`; the parent module owns the shared contract.

/// Evaluate one code-mode line against the store; top-level `;` chains
/// commands.
///
/// # Errors
///
/// Returns `Err` when the store cannot be read or a dispatched command
/// refuses the request.
pub fn Fn(Store: &Path, Line: &str, Watched: &mut usize) -> Result<(), String> {
	for Segment in super::Segments::Fn(Line) {
		super::Eval_One::Fn(Store, Segment.trim(), Watched)?;
	}

	Ok(())
}

use std::path::Path;
