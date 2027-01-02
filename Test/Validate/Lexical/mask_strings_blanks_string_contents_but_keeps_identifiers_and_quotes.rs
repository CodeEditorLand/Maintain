//! # Test::Validate::Lexical::mask_strings_blanks_string_contents_but_keeps_identifiers_and_quotes: Mask strings blanks string contents but keeps identifiers and quotes.

/// Mask strings blanks string contents but keeps identifiers and quotes.
#[test]
fn mask_strings_blanks_string_contents_but_keeps_identifiers_and_quotes() {
	let Source =
		"globalThis.__LandTiers; const Message = \"globalThis.__LandTiers\";";

	let Masked = Parse::Lexical::Mask_Strings::Fn(Source);

	assert_eq!(Masked.len(), Source.len());

	assert_eq!(Masked.matches("__LandTiers").count(), 1);

	assert!(Masked.starts_with("globalThis.__LandTiers"));
}

use ::ValidateModel::Parse;
