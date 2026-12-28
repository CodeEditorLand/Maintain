//! # Format::Context::Tree::Vendored: Whether `Parts` is inside `Dependency/<Vendor>/Dependency/<Fork>`.
//!
//! ## Contract
//!
//! - `Fn`: Whether `Parts` is inside `Dependency/<Vendor>/Dependency/<Fork>`.
//!
//! ## Limits
//!
//! - One leaf of `Format::Context::Tree`; the parent module owns the shared
//!   contract.

/// Whether `Parts` is inside `Dependency/<Vendor>/Dependency/<Fork>`.
///
/// The rule is positional, not a name list: the first segment called
/// `Dependency` is the wrapper, the second opens the vendored fork, and a
/// path that continues past the second is inside it. A file sitting at the
/// second segment itself is still the repository's own, so it is kept.
pub fn Fn(Parts:&[String]) -> bool {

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
