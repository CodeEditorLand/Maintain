//! # Maintain::Test::Eliminate::Integration::LoopURI: method-call initialisers are kept
//!
//! ## Contract
//!
//! - `LoopURIIntoIfLetParse`: assert a method-call initialiser feeding an `if
//!   let` inside a `for` loop is unchanged.
//! - `MUST` keep it: a method call is not a plain name (mechanism:
//!   `assert_unchanged`).
//!
//! ## Limits
//!
//! - Does not compile the snippet; the assertion is textual only.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

/// Assert a method-call initialiser feeding an `if let` in a loop is unchanged.
#[test]
fn LoopURIIntoIfLetParse() {
	super::assert_unchanged(
		r#"fn f(additions: &[String], folders: &mut Vec<String>) {
            for addition in additions {
                let URI = addition.as_str();

                if let Some(Parsed) = URI.strip_prefix("file://") {
                    folders.push(Parsed.to_string());
                }
            }
        }"#,
	);
}
