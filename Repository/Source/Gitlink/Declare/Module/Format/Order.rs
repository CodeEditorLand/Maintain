//! # Repository::Gitlink::Declare::Module::Format::Order: where a key sorts: `path`, `url`, `ignore`, `branch`, then everything else by name

/// Where a key sorts: `path`, `url`, `ignore`, `branch`, then everything else
/// by name.
pub fn Fn(Key: &str) -> (u8, String) {
	(
		match Key {
			"path" => 0,

			"url" => 1,

			"ignore" => 2,

			"branch" => 3,

			_ => 4,
		},
		Key.to_string(),
	)
}
