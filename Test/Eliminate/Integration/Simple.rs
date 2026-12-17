//! # Maintain::Test::Eliminate::Integration::Simple
//!
//! ## What this is
//!
//! Integration test: plain literal inlined at its single use site
//! (`SimpleInline`).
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
fn SimpleInline() {
	super::assert_eliminates_and_compiles(
		r#"fn f() -> i32 { let X = 5; X }"#,
		r#"fn f() -> i32 { 5 }"#,
		"",
		"Simple__SimpleInline",
	);
}
