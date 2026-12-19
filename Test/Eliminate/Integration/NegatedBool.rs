//! # Maintain::Test::Eliminate::Integration::NegatedBool: call initialiser stays unchanged
//!
//! ## Contract
//!
//! - `assert_unchanged(<Input>)`: the Eliminate transform returns no
//!   replacement for a `let` bound to a method call guarded by `!`.
//! - `MUST` keep the `NegatedBoolGuardInlined` snippet unchanged because the
//!   initialiser is not a plain name.
//!
//! ## Limits
//!
//! - Proves only this snippet; it does not prove the transform never rewrites a
//!   negated guard elsewhere.
//! - Nothing at this level: an assertion failure fails the test.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

/// Assert a `let` bound to a call and tested with `!` is unchanged.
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
