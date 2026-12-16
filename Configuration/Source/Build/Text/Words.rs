//! # Build::Text::Words: a PascalCase name to its lowercase words
//!
//! ## What this is
//!
//! Walks a PascalCase name, starts a new word at each lowercase-to-uppercase
//! boundary, and returns every word lowercased.
//!
//! ## Why it exists
//!
//! The bundle identifier is the lowercase words of the product name joined
//! by dots, so `NodeEnvironment` must become `node` and `environment`. The
//! same transform feeds every flavour word the build appends.
//!
//! ## What it refuses
//!
//! - A lost acronym: consecutive capitals stay one word.
//! - A locale-dependent case: ASCII lowercasing is the contract.
//! - A panic on an empty string: the answer is an empty vector.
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

#[cfg(test)]
mod Tests {

	use super::*;

	#[test]
	fn test_single_word() {
		assert_eq!(Fn("Hello"), vec!["hello"]);

		assert_eq!(Fn("World"), vec!["world"]);
	}

	#[test]
	fn test_two_words() {
		assert_eq!(Fn("HelloWorld"), vec!["hello", "world"]);

		assert_eq!(Fn("NodeEnvironment"), vec!["node", "environment"]);
	}

	#[test]
	fn test_multiple_words() {
		assert_eq!(Fn("TauriAppsTauri"), vec!["tauri", "apps", "tauri"]);

		assert_eq!(
			Fn("MyAwesomeAppName"),
			vec!["my", "awesome", "app", "name"]
		);
	}

	#[test]
	fn test_empty_string() {
		assert_eq!(Fn(""), Vec::<String>::new());
	}

	#[test]
	fn test_all_lowercase() {
		assert_eq!(Fn("hello"), vec!["hello"]);
	}

	#[test]
	fn test_all_uppercase() {
		assert_eq!(Fn("HELLO"), vec!["hello"]);
	}

	#[test]
	fn test_single_character() {
		assert_eq!(Fn("A"), vec!["a"]);

		assert_eq!(Fn("a"), vec!["a"]);
	}
}
