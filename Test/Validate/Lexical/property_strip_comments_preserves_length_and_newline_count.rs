//! # Test::Validate::Lexical::property_strip_comments_preserves_length_and_newline_count: Property strip comments preserves length and newline count.

/// Property strip comments preserves length and newline count.
#[test]
fn property_strip_comments_preserves_length_and_newline_count() {

	let mut Random = Mulberry32(0x51C0DE);

	for _ in 0..300 {
		let mut Parts:Vec<String> = Vec::new();

		for _ in 0..RandomInt(&mut Random, 1, 12) {
			match RandomInt(&mut Random, 0, 5) {
				0 => {
					Parts.push(format!(
						"// {}",

						RandomWord(
							&mut Random,

							8,

							"abcdefghijklmnopqrstuvwxyz"
						)
					))
				},

				1 => {
					Parts.push(format!(
						"/* {} */",

						RandomWord(
							&mut Random,

							5,

							"abcdefghijklmnopqrstuvwxyz"
						)
					))
				},

				2 => {
					Parts.push(format!(
						"\"{}//{}\"",

						RandomWord(
							&mut Random,

							5,

							"abcdefghijklmnopqrstuvwxyz"
						),

						RandomWord(
							&mut Random,

							3,

							"abcdefghijklmnopqrstuvwxyz"
						)
					))
				},

				3 => Parts.push(String::from("'abc/*x*/'")),

				4 => Parts.push(String::from("<!-- c -->")),

				_ => {
					Parts.push(RandomWord(
						&mut Random,

						6,

						"abcdefghijklmnopqrstuvwxyz",
					))
				},
			}
		}

		let Source = Parts.join("\n");

		let Stripped = Parse::Strip_Comments(&Source);

		assert_eq!(Stripped.len(), Source.len());

		assert_eq!(
			Stripped.matches('\n').count(),

			Source.matches('\n').count()
		);
	}
}

use ::ValidateModel::Parse;

use crate::Support::Generator::Mulberry32::Fn as Mulberry32;
use crate::Support::Generator::Random_Integer::Fn as RandomInt;
use crate::Support::Generator::Random_Word::Fn as RandomWord;
