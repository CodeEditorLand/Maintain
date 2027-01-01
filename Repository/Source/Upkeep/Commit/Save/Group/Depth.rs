//! # Repository::Upkeep::Commit::Save::Group::Depth: How deep a directory sits, for the deepest-first order.

/// How deep a directory sits, for the deepest-first order.
pub fn Fn(Directory:&str) -> usize {

	match Directory.is_empty() {
		true => 0,

		false => Directory.matches('/').count() + 1,
	}
}
