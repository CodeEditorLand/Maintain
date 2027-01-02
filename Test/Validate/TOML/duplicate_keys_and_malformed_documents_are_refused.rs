//! # Test::Validate::TOML::duplicate_keys_and_malformed_documents_are_refused: Duplicate keys and malformed documents are refused.

/// Duplicate keys and malformed documents are refused.
#[test]
fn duplicate_keys_and_malformed_documents_are_refused() {
	let Duplicate =
		Parse::TOML::TOML::Fn("[alias]\nland-a = \"x\"\nland-a = \"y\"\n", "dup.toml")
			.expect_err("duplicate key refused");

	assert!(Duplicate.to_lowercase().contains("duplicate key"), "{Duplicate}");

	assert!(
		Parse::TOML::TOML::Fn("[pair.a]\nx = \"1\"\n[pair.a]\nx = \"2\"\n", "dup.toml")
			.is_err()
	);

	for Source in [
		"[unterminated\n",
		"key = \"unterminated\n",
		"key without equals\n",
		"key = [1, 2\n",
		"key = \"value\" trailing\n",
		"key = { a = 1\n",
	] {
		assert!(Parse::TOML::TOML::Fn(Source, "bad.toml").is_err(), "{Source}");
	}
}

use ::ValidateModel::Parse;
