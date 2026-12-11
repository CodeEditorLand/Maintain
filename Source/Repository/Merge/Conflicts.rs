//! # Repository::Merge::Conflicts: how many paths the index reports
//!
//! ## What this is
//!
//! The count of conflicted paths after a merge attempt.
//!
//! ## Why it exists
//!
//! A merge that leaves conflicts is a fact the report must carry, and the
//! index is the only authority. One expression keeps the count and the
//! report from disagreeing.
//!
//! ## What it refuses
//!
//! - An unreadable conflict list: `0`, because a failed read is not a count
//!   of conflicts.
//!
//! Implementation detail: `Fn` is the only function here.

/// How many paths the index reports as conflicted.
pub fn Fn(Index:&git2::Index) -> usize {
	Index.conflicts().map(|Each| Each.flatten().count()).unwrap_or(0)
}
