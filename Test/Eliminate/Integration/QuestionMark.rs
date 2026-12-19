//! # Maintain::Test::Eliminate::Integration::QuestionMark: `?` initialiser stays unchanged
//!
//! ## Contract
//!
//! - `assert_unchanged(<Input>)`: the Eliminate transform returns no
//!   replacement for a `let` bound to a `map_err` call ending in `?`.
//! - `MUST` keep the `QuestionMarkInlined` snippet unchanged because the
//!   initialiser is a method call, not a plain name.
//!
//! ## Limits
//!
//! - Proves only this snippet; it does not prove the transform never rewrites a
//!   `?` expression elsewhere.
//! - Nothing at this level: an assertion failure fails the test.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

/// Assert a `let` bound to a `map_err` call with `?` is unchanged.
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
