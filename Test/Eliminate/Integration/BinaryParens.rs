//! # Maintain::Test::Eliminate::Integration::BinaryParens: binary initialisers are kept
//!
//! ## Contract
//!
//! - `BinaryExprParens`: assert `let X = A + B; let _ = Y * X;` is unchanged.
//! - `BinaryExprNoParensInFnArg`: assert `let X = A + B; foo(X);` is unchanged.
//! - `MUST` keep a binary-expression initialiser: an operator is not a plain
//!   name (mechanism: `assert_unchanged`).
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

/// Assert a binary initialiser is unchanged when used in a multiplication.
#[test]
fn BinaryExprParens() {
	super::assert_unchanged("fn f() { let X = A + B; let _ = Y * X; }");
}

/// Assert a binary initialiser is unchanged when passed as a function argument.
#[test]
fn BinaryExprNoParensInFnArg() {
	super::assert_unchanged("fn f() { let X = A + B; foo(X); }");
}
