//! # Maintain::Test::Eliminate::Integration::BinaryParens
//!
//! ## What this is
//!
//! Integration test: a binary expression initialiser is kept - an operator is
//! not a plain name (`BinaryExprParens`, `BinaryExprNoParensInFnArg`).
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
fn BinaryExprParens() {
	super::assert_unchanged("fn f() { let X = A + B; let _ = Y * X; }");
}

#[test]
fn BinaryExprNoParensInFnArg() {
	super::assert_unchanged("fn f() { let X = A + B; foo(X); }");
}
