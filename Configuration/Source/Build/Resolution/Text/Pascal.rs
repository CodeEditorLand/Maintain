//! # Build::Resolution::Text::Pascal: delimiter-separated text to PascalCase
//!
//! ## Contract
//!
//! - `Fn(&str) -> String`: splits on `-` and `_`, drops empty segments,
//!   upper-cases the first character of each segment and joins them without a
//!   delimiter.
//! - `MUST` raise only the first character of each segment; the rest of the
//!   segment is copied unchanged.
//! - `MUST` return an empty string for an empty or delimiter-only input.
//!
//! ## Limits
//!
//! - Does not split on whitespace or any delimiter other than `-` and `_`.
//! - Uses Unicode `char::to_uppercase` for the first character, not an ASCII
//!   case table.
//!
//! Implementation detail: the inline test names are the discovery identity
//! of the case and are not renamed.

/// Convert delimiter-separated text to PascalCase.
pub fn Fn(Text:&str) -> String {
	Text.split(['-', '_'])
		.filter(|Segment| !Segment.is_empty())
		.map(|Segment| {
			let mut Characters = Segment.chars();

			Characters.next().map_or(String::new(), |First| {
				First.to_uppercase().collect::<String>() + Characters.as_str()
			})
		})
		.collect()
}

/// Proves the delimiter split and first-character casing; refuses locale or
/// inner-word casing changes.
#[cfg(test)]
mod Tests {

	/// Asserts kebab-case segments become PascalCase words.
	#[test]
	fn test_kebab_case() {
		assert_eq!(Fn("development"), "Development");

		assert_eq!(Fn("node-version"), "NodeVersion");

		assert_eq!(Fn("tauri-apps"), "TauriApps");
	}

	/// Asserts snake_case segments become PascalCase words.
	#[test]
	fn test_snake_case() {
		assert_eq!(Fn("node_environment"), "NodeEnvironment");

		assert_eq!(Fn("my_variable_name"), "MyVariableName");
	}

	/// Asserts both delimiters split in one input.
	#[test]
	fn test_mixed_delimiters() {
		assert_eq!(Fn("tauri-apps_tauri"), "TauriAppsTauri");

		assert_eq!(Fn("my-app_name"), "MyAppName");
	}

	/// Asserts an empty input returns an empty string.
	#[test]
	fn test_empty_string() {
		assert_eq!(Fn(""), "");
	}

	/// Asserts delimiter-only input drops every empty segment.
	#[test]
	fn test_only_delimiters() {
		assert_eq!(Fn("---"), "");

		assert_eq!(Fn("___"), "");

		assert_eq!(Fn("-_-"), "");
	}

	/// Asserts only the first character is raised, leaving the rest unchanged.
	#[test]
	fn test_single_word() {
		assert_eq!(Fn("hello"), "Hello");

		assert_eq!(Fn("WORLD"), "WORLD");
	}

	use super::*;
}
