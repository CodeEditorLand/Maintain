//! # Maintain::Test::Eliminate::Integration::StructLiteral: struct-literal and operator initialisers stay unchanged
//!
//! ## Contract
//!
//! - `assert_unchanged(<Input>)`: the Eliminate transform returns no
//!   replacement for a `let` bound to a struct literal or a binary expression.
//! - `MUST` keep the `StructInlined` and `StructFieldsInlined` snippets
//!   unchanged because neither initialiser is a plain name.
//!
//! ## Limits
//!
//! - Proves only these two snippets; it does not prove the transform never
//!   rewrites a struct field expression elsewhere.
//! - Nothing at this level: an assertion failure fails the test.
//!
//! Test harness: the two test functions share the Eliminate transform
//! fixture.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

/// Assert a `let` bound to a struct literal is unchanged.
#[test]
fn StructInlined() {
	super::assert_unchanged(
		"fn f() { let Opts = MyOpts { a: 1u32, b: 2u32 }; call(Opts); }",
	);
}

/// Assert `let` bindings bound to binary expressions used in struct fields
/// are unchanged.
#[test]
fn StructFieldsInlined() {
	super::assert_unchanged(
		r#"fn make(n: u32) -> Point {
            let X = n * 2;
            let Y = n + 1;
            Point { x: X, y: Y }
        }"#,
	);
}
