//! # Repository::Gitlink::Declare::Module::Link::Branch: The branch a missing section should carry, when the child is on one.

/// The branch a missing section should carry, when the child is on one.
pub fn Fn(At: &Path, Path: &str) -> Option<String> {
	git2::Repository::open(At.join(Path))
		.ok()?
		.head()
		.ok()?
		.shorthand()
		.ok()
		.map(str::to_string)
}

use std::path::Path;
