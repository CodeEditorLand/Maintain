//! # Maintain::Test::Eliminate::Integration::NegatedBool
//!
//! ## What this is
//!
//! Integration test: a call initialiser is kept - a call is not a plain name
//! (`NegatedBoolGuardInlined`).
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
fn NegatedBoolGuardInlined() {
	super::assert_unchanged(
		r#"fn f(Scheme: &str) -> Result<(), String> {
            let IsKnown = ALLOWED.contains(&Scheme);
            if !IsKnown {
                return Err("unknown scheme".into());
            }
            Ok(())
        }"#,
	);
}
