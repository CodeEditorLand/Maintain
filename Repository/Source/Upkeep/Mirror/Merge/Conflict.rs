//! # Repository::Upkeep::Mirror::Merge::Conflict: how many paths the index reports
//!
//! ## Contract
//!
//! - `Fn(Index: &git2::Index) -> usize`: count conflicted paths reported by
//!   `Index.conflicts()`.
//! - Returns `0` when the conflict list cannot be read (mechanism: `Result` via
//!   `unwrap_or(0)`).
//!
//! ## Limits
//!
//! - Does not distinguish conflict kinds or resolve anything.

/// How many paths the index reports as conflicted.
pub fn Fn(Index:&git2::Index) -> usize {

	Index.conflicts().map(|Each| Each.flatten().count()).unwrap_or(0)
}
