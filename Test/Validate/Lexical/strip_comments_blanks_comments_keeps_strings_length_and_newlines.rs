//! # Test::Validate::Lexical::strip_comments_blanks_comments_keeps_strings_length_and_newlines: Strip comments blanks comments keeps strings length and newlines.

/// Strip comments blanks comments keeps strings length and newlines.
#[test]
fn strip_comments_blanks_comments_keeps_strings_length_and_newlines() {
	let Source = [
		"const URL = \"http://example.test/#not-a-comment\"; // real comment",
		"/* block",
		"   comment */ const Keep = 1;",
		"<!-- html comment -->",
		"const Template = `line // not comment`;",
	]
	.join("\n");

	let Stripped = Parse::Lexical::Strip_Comments::Fn(&Source);

	assert_eq!(Stripped.len(), Source.len());

	assert_eq!(Stripped.matches('\n').count(), Source.matches('\n').count());

	assert!(Stripped.contains("http://example.test/#not-a-comment"));

	assert!(Stripped.contains("`line // not comment`"));

	assert!(!Stripped.contains("real comment"));

	assert!(!Stripped.contains("block"));

	assert!(!Stripped.contains("html comment"));

	assert!(Stripped.contains("const Keep = 1;"));
}

use ::ValidateModel::Parse;
