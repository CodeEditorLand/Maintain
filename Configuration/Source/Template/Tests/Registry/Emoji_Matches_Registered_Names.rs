//! # Template::Tests::Registry::Emoji_Matches_Registered_Names: Assert every registered name answers its emoji and an unregistered name answers none.

/// Assert every registered name answers its emoji and an unregistered name
/// answers none.
#[test]
fn Emoji_Matches_Registered_Names() {
	let Names = crate::Template::Registry::Names;

	assert!(!Names.is_empty(), "every Element exports a template");

	for Name in Names {
		assert!(
			crate::Template::Registry::Emoji(Name).is_some(),
			"{Name} answers its declared emoji"
		);
	}

	assert_eq!(
		crate::Template::Registry::Emoji("NoSuchElement"),
		None,
		"an unknown Element name answers no emoji"
	);
}
