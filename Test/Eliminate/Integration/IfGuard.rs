//! # Maintain::Test::Eliminate::Integration::IfGuard: call initialisers are kept
//!
//! ## Contract
//!
//! - `InlineIntoIfGuard`: assert an `await`/call initialiser feeding an `if`
//!   condition is unchanged.
//! - `MUST` keep it: a call is not a plain name (mechanism:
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

/// Assert an `await`/call initialiser feeding an `if` condition is unchanged.
#[test]
fn InlineIntoIfGuard() {
	super::assert_unchanged(
		r#"async fn f(val: u32) -> Result<(), String> {
            let Status = check(val).await.map_err(|e: String| e)?;
            if Status {
                Ok(())
            } else {
                Err("failed".into())
            }
        }"#,
	);
}
