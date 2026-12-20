//! # Maintain::Test::Eliminate::Integration::ClosureCaptureKept: closures and captures are kept
//!
//! ## Contract
//!
//! - `ClosureCaptureKept`: assert a literal capture is inlined into the closure
//!   while the impure closure binding itself is kept.
//! - `PreCloneClosureValueInlined`: assert a captured local used inside an
//!   immediately invoked closure is unchanged.
//! - `MUST` keep a closure initialiser: a closure is not a plain name; a
//!   literal capture may still be inlined into the closure body (mechanism:
//!   `assert_eliminates` and `assert_unchanged`).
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

/// Assert a literal capture is inlined into the closure and the closure
/// binding is kept.
#[test]
fn ClosureCaptureKept() {
	super::assert_eliminates(
		"fn f() { let X = 42i32; let F = move || X; call(F); }",
		"fn f() { let F = move || 42i32; call(F); }",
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
