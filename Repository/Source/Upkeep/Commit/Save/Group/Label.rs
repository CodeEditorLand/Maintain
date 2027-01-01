//! # Repository::Upkeep::Commit::Save::Group::Label: The directory a commit names, or the repository root.

/// The directory a commit names, or the repository root.
pub fn Fn(Directory: &str) -> &str {
	match Directory.is_empty() {
		true => "(repository root)",

		false => Directory,
	}
}
