//! # Maintain::Test::Eliminate::Integration::StructLiteral
//!
//! ## What this is
//!
//! Integration test: struct-literal and operator initialisers are kept - none
//! is a plain name (`StructInlined`, `StructFieldsInlined`).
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
fn StructInlined() {
	super::assert_unchanged(
		"fn f() { let Opts = MyOpts { a: 1u32, b: 2u32 }; call(Opts); }",
	);
}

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
