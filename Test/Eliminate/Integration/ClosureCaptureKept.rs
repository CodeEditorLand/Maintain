//! # Maintain::Test::Eliminate::Integration::ClosureCaptureKept
//!
//! ## What this is
//!
//! Integration test: a closure value and a captured variable are both kept - a
//! closure initialiser is not a plain name and a captured read is refused
//! (`ClosureCaptureKept`, `PreCloneClosureValueInlined`).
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
fn ClosureCaptureKept() {
	super::assert_unchanged(
		"fn f() { let X = 42i32; let F = move || X; call(F); }",
	);
}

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
