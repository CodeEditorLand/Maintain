//! # Repository::Upkeep::Mirror::Rebase::Check::Conflicts: How many paths the index reports as conflicted.

/// How many paths the index reports as conflicted.
pub fn Fn(Index:&git2::Index) -> usize {

	Index.conflicts().map(|Each| Each.flatten().count()).unwrap_or(0)
}
