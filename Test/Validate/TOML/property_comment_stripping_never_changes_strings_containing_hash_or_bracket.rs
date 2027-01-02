//! # Test::Validate::TOML::property_comment_stripping_never_changes_strings_containing_hash_or_bracket: Property comment stripping never changes strings containing hash or bracket.

/// Property comment stripping never changes strings containing hash or bracket.
#[test]
fn property_comment_stripping_never_changes_strings_containing_hash_or_bracket()

{

	let mut Random = Mulberry32(0xABCDEF);

	for _ in 0..200 {
		let Key = RandomWord(&mut Random, 4, "abcdefghijklmnopqrstuvwxyz");

		let Value = RandomTrickyString(&mut Random);

		let Text = format!(
			"# leading comment\n[table]\n{Key} = {} # trailing\n",

			Escape_Basic(&Value)
		);

		assert_eq!(
			Parse::TOML(&Text, "comment.toml")
				.expect("valid TOML")
				.get("table")
				.and_then(|Each| Each.get(&Key))
				.and_then(toml::Value::as_str),

			Some(Value.as_str())
		);
	}
}

use ::ValidateModel::Parse;

use crate::Support::Generator::Mulberry32::Fn as Mulberry32;
use crate::Support::Generator::Random_Word::Fn as RandomWord;
use crate::Support::Generator::Random_Tricky_String::Fn as RandomTrickyString;
use crate::Support::TOML::Escape_Basic::Fn as Escape_Basic;
