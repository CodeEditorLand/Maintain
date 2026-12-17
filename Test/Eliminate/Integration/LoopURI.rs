//! # Maintain::Test::Eliminate::Integration::LoopURI
//!
//! ## What this is
//!
//! Integration test: a method-call initialiser is kept - a method call is not
//! a plain name (`LoopURIIntoIfLetParse`).
//!
//! ## What it refuses
//!
//! - Nothing at this level: an assertion failure fails the test.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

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
