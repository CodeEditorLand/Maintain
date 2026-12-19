//! # Maintain::Test::Eliminate::Integration::CastExpr: cast initialisers are kept
//!
//! ## Contract
//!
//! - `CastExprInlined`: assert `let Code = 42u64 as i32; app_exit(Code);` is
//!   unchanged.
//! - `CastExprNeedsParen`: assert `let X = 10u64 as u16; let _ = X + 1;` is
//!   unchanged.
//! - `MUST` keep a cast-expression initialiser: a cast is not a plain name
//!   (mechanism: `assert_unchanged`).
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

/// Assert a cast initialiser passed to a call is unchanged.
#[test]
fn CastExprInlined() {
	super::assert_unchanged(
		"fn f() { let Code = 42u64 as i32; app_exit(Code); }",
	);
}

/// Assert a cast initialiser used in an addition is unchanged.
#[test]
fn CastExprNeedsParen() {
	super::assert_unchanged("fn f() { let X = 10u64 as u16; let _ = X + 1; }");
}
