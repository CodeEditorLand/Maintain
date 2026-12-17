//! # Maintain::Test::Eliminate::Integration::Shadow
//!
//! ## What this is
//!
//! Integration test: shadowed bindings each get inlined independently
//! (`ShadowFirstThenInline`).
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
fn ShadowFirstThenInline() {
	// Rename the outer function to avoid a recursive call to itself.
	super::assert_eliminates_and_compiles(
		"fn f() { let X = 1i32; f2(X); let X = 2i32; g(X); }",
		"fn f() { f2(1i32); g(2i32); }",
		"fn f2(_: i32) {} fn g(_: i32) {}",
		"Shadow__ShadowFirstThenInline",
	);
}
