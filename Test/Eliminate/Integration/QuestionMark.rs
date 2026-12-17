//! # Maintain::Test::Eliminate::Integration::QuestionMark
//!
//! ## What this is
//!
//! Integration test: a `?`/method-call initialiser is kept - a method call is
//! not a plain name (`QuestionMarkInlined`).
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
fn QuestionMarkInlined() {
	super::assert_unchanged(
		r#"
            async fn f() -> Result<(), String> {
                let X = foo().map_err(|e: String| e)?;

                bar(X);

                Ok(())
            }
        "#,
	);
}
