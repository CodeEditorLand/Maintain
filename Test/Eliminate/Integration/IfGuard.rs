//! # Maintain::Test::Eliminate::Integration::IfGuard
//!
//! ## What this is
//!
//! Integration test: a call/await initialiser is kept - a call is not a plain
//! name (`InlineIntoIfGuard`).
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
