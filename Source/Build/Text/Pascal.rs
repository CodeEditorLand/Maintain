
//! # Build::Text::Pascal: delimiter-separated text to PascalCase
//!
//! ## What this is
//!
//! Splits on `-` and `_`, drops empty segments, upper-cases the first
//! character of each segment, and joins them without a delimiter.
//!
//! ## Why it exists
//!
//! A profile, a dependency source and a compiler variant are each typed in
//! kebab-case or snake_case, and each must become one PascalCase word inside
//! the generated product name. One transform means `node-environment`,
//! `node_environment` and `NodeEnvironment` all name the same product.
//!
//! ## What it refuses
//!
//! - An empty segment: consecutive delimiters contribute nothing.
//! - A case change inside a segment: only the first character is raised.
//! - A panic on an empty string: the answer is an empty string.
//!
//! Implementation detail: the inline test names are the discovery identity
//! of the case and are not renamed.

/// Convert delimiter-separated text to PascalCase.
pub fn Fn(Text:&str) -> String {
	Text.split(|Character:char| Character == '-' || Character == '_')
		.filter(|Segment| !Segment.is_empty())
		.map(|Segment| {
			let mut Characters = Segment.chars();

			Characters.next().map_or(String::new(), |First| {
				First.to_uppercase().collect::<String>() + Characters.as_str()
			})
		})
		.collect()
}

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn test_kebab_case() {
		assert_eq!(Fn("development"), "Development");

		assert_eq!(Fn("node-version"), "NodeVersion");

		assert_eq!(Fn("tauri-apps"), "TauriApps");
	}

	#[test]
	fn test_snake_case() {
		assert_eq!(Fn("node_environment"), "NodeEnvironment");

		assert_eq!(Fn("my_variable_name"), "MyVariableName");
	}

	#[test]
	fn test_mixed_delimiters() {
		assert_eq!(Fn("tauri-apps_tauri"), "TauriAppsTauri");

		assert_eq!(Fn("my-app_name"), "MyAppName");
	}

	#[test]
	fn test_empty_string() {
		assert_eq!(Fn(""), "");
	}

	#[test]
	fn test_only_delimiters() {
		assert_eq!(Fn("---"), "");

		assert_eq!(Fn("___"), "");

		assert_eq!(Fn("-_-"), "");
	}

	#[test]
	fn test_single_word() {
		assert_eq!(Fn("hello"), "Hello");

		assert_eq!(Fn("WORLD"), "WORLD");
	}
}
