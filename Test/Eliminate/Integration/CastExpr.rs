//! # Maintain::Test::Eliminate::Integration::CastExpr
//!
//! ## What this is
//!
//! Integration test: a cast expression initialiser is kept - a cast is not a
//! plain name (`CastExprInlined`, `CastExprNeedsParen`).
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
fn CastExprInlined() {
	super::assert_unchanged(
		"fn f() { let Code = 42u64 as i32; app_exit(Code); }",
	);
}

#[test]
fn CastExprNeedsParen() {
	super::assert_unchanged("fn f() { let X = 10u64 as u16; let _ = X + 1; }");
}
