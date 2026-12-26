//! # Build::Resolution::Text::Word: a PascalCase name to its lowercase words
//!
//! ## Contract
//!
//! - `Fn(&str) -> Vec<String>`: starts a new word at each non-uppercase-to-
//!   uppercase boundary and returns every word ASCII-lowercased.
//! - `MUST` keep consecutive capitals in one word.
//! - `MUST` return an empty vector for an empty input.
//!
//! ## Limits
//!
//! - Does not split an acronym from a following capitalised word (`XMLParser`
//!   stays one word).
//! - Lowercases ASCII only; non-ASCII characters are preserved unchanged.
//!
//! Implementation detail: the inline test names are the discovery identity
//! of the case and are not renamed.

/// Convert a PascalCase name to its lowercase words.
pub fn Fn(Text:&str) -> Vec<String> {

	match Text.is_empty() {
		true => {
			return Vec::new();
		},

		false => {},
	}

	let mut Words = Vec::new();

	let mut CurrentWord = String::new();

	let mut LastCharWasUppercase = false;

	for Character in Text.chars() {
		match Character.is_uppercase() {
			true => {
				match !CurrentWord.is_empty() && !LastCharWasUppercase {
					true => {
						Words.push(CurrentWord.to_ascii_lowercase());

						CurrentWord.clear();
					},

					false => {},
				}

				CurrentWord.push(Character);

				LastCharWasUppercase = true;
			},

			false => {
				CurrentWord.push(Character);

				LastCharWasUppercase = false;
			},
		}
	}

	match CurrentWord.is_empty() {
		true => {},

		false => {
			Words.push(CurrentWord.to_ascii_lowercase());
		},
	}

	Words
}

/// Proves word-boundary splitting and ASCII lowercasing; refuses acronym
/// boundary splitting.
#[cfg(test)]
mod Tests {
	/// Asserts a single capitalised word yields one lowercase word.
	#[test]
	fn test_single_word() {
		assert_eq!(Fn("Hello"), vec!["hello"]);

		assert_eq!(Fn("World"), vec!["world"]);
	}

	/// Asserts a lowercase-to-uppercase boundary starts a new word.
	#[test]
	fn test_two_words() {
		assert_eq!(Fn("HelloWorld"), vec!["hello", "world"]);

		assert_eq!(Fn("NodeEnvironment"), vec!["node", "environment"]);
	}

	/// Asserts each lowercase-to-uppercase boundary starts a new word.
	#[test]
	fn test_multiple_words() {
		assert_eq!(Fn("TauriAppsTauri"), vec!["tauri", "apps", "tauri"]);

		assert_eq!(
			Fn("MyAwesomeAppName"),

			vec!["my", "awesome", "app", "name"]
		);
	}

	/// Asserts an empty input yields an empty vector.
	#[test]
	fn test_empty_string() {
		assert_eq!(Fn(""), Vec::<String>::new());
	}

	/// Asserts an all-lowercase input stays one word.
	#[test]
	fn test_all_lowercase() {
		assert_eq!(Fn("hello"), vec!["hello"]);
	}

	/// Asserts consecutive capitals stay one word and are lowercased.
	#[test]
	fn test_all_uppercase() {
		assert_eq!(Fn("HELLO"), vec!["hello"]);
	}

	/// Asserts a single character yields one lowercase word.
	#[test]
	fn test_single_character() {
		assert_eq!(Fn("A"), vec!["a"]);

		assert_eq!(Fn("a"), vec!["a"]);
	}

	use super::*;
}
