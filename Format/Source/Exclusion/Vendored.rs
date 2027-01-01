//! # Format::Exclusion::Vendored: whether a path is inside a vendored fork
//!
//! ## Contract
//!
//! - `Fn(Parts) -> bool`: whether the descriptor declares a vendored fork rule
//!   and `Parts` is inside `Dependency/<Vendor>/Dependency/<Fork>`: the first
//!   segment named `Dependency` is the wrapper, the second opens the vendored
//!   fork, and a path that continues past the second is inside it; a file
//!   sitting at the second segment itself is still the repository's own and is
//!   kept.
//!
//! ## Limits
//!
//! - Positional, not a name list; the rule's existence is the descriptor's
//!   `Vendored` flag.

/// Whether `Parts` is inside a vendored fork declared by the descriptor.
pub fn Fn(Parts: &[String]) -> bool {
	if !super::Source::Rules().iter().any(|Each| Each.Vendored) {
		return false;
	}

	let mut Seen = 0usize;

	for (Index, Name) in Parts.iter().enumerate() {
		match Name.as_str() {
			"Dependency" => {
				Seen += 1;

				if Seen == 2 {
					return Index + 1 < Parts.len();
				}
			},

			_ => {},
		}
	}

	false
}
