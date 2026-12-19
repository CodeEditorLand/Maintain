//! # Maintain::Test::Eliminate::Integration::ClosureCaptureKept: closures and captures are kept
//!
//! ## Contract
//!
//! - `ClosureCaptureKept`: assert a closure initialiser and its captured
//!   variable are unchanged.
//! - `PreCloneClosureValueInlined`: assert a captured local used inside an
//!   immediately invoked closure is unchanged.
//! - `MUST` keep a closure initialiser and a captured read: a closure is not a
//!   plain name and a capture is not inlinable (mechanism: `assert_unchanged`).
//!
//! ## Limits
//!
//! - Does not compile these snippets; the assertions are textual only.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

/// Assert a closure initialiser and its capture are unchanged.
#[test]
fn ClosureCaptureKept() {
	super::assert_unchanged(
		"fn f() { let X = 42i32; let F = move || X; call(F); }",
	);
}

/// Assert a captured local used in an immediately invoked closure is unchanged.
#[test]
fn PreCloneClosureValueInlined() {
	super::assert_unchanged(
		r#"fn f(val: i32) -> i32 {
            let Clone = val.wrapping_add(1);
            let Result = (move || Clone)();
            Result
        }"#,
	);
}
