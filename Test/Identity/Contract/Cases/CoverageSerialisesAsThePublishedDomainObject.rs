//! # Test::Identity::Contract::Cases::CoverageSerialisesAsThePublishedDomainObject: Assert `Complete` and `Unresolved` coverage serialise as the published `{ Digest, Coverage }` object.

/// Assert `Complete` and `Unresolved` coverage serialise as the published
/// `{ Digest, Coverage }` object.
#[test]
fn Fn() {

	let Text =
		"bc1fafb66b38e7099166b200aed76d483b6c1f7460c06d7402380aa24b768e36";

	assert_eq!(
		serde_json::to_string(&Coverage::Enum::Complete(
			Digest::Type::Parse(Text).expect("the published digest parses"),
		))
		.expect("the coverage serialises"),

		format!(r#"{{"Digest":"{Text}","Coverage":"Complete"}}"#)
	);

	assert_eq!(
		serde_json::to_string(&Coverage::Enum::Unresolved)
			.expect("the coverage serialises"),

		r#"{"Digest":"","Coverage":"Unresolved"}"#
	);
}

use Identity::{Coverage, Digest};
