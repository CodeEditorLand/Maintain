//! # Test::Identity::Derivation::Support::Complete: One domain, complete, with a digest that is unique to its label.

/// One domain, complete, with a digest that is unique to its label.
pub(crate) fn Fn(Label:&str) -> Coverage::IdentityCoverageEnum {

	let mut Text =
		Label.bytes().map(|Each| format!("{Each:02x}")).collect::<String>();

	Text.push_str(&"0".repeat(64 - Text.len()));

	Coverage::IdentityCoverageEnum::Complete(
		Digest::IdentityDigest::Parse(&Text)
			.expect("the label's digest is 64 characters"),
	)
}

use Identity::{Coverage, Digest};
