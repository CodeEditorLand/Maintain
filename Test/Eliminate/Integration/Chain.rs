//! # Maintain::Test::Eliminate::Integration::Chain
//!
//! ## What this is
//!
//! Integration test: chained single-use bindings collapse across multiple
//! passes (`ChainInline`, `ChainOfThreeInlined`).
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
fn ChainInline() {
	super::assert_eliminates_and_compiles(
		"fn f() { let A = 1u32; let B = A; g(B); }",
		"fn f() { g(1u32); }",
		"fn g(_: u32) {}",
		"Chain__ChainInline",
	);
}

#[test]
fn ChainOfThreeInlined() {
	super::assert_eliminates_and_compiles(
		"fn f() { let A = 1u32; let B = A; let C = B; use_it(C); }",
		"fn f() { use_it(1u32); }",
		"fn use_it(_: u32) {}",
		"Chain__ChainOfThreeInlined",
	);
}
