//! # Maintain::Test::Eliminate::Integration::TypeAnnotation: typed `let` bindings stay unchanged
//!
//! ## Contract
//!
//! - `assert_unchanged(<Input>)`: the Eliminate transform returns no
//!   replacement for a `let` with a type annotation.
//! - `MUST` keep the `TypeAnnotationKept` and `TypeAnnotatedArrayKept` snippets
//!   unchanged because the annotation is not carried to the use site.
//!
//! ## Limits
//!
//! - Proves only these two snippets; it does not prove the transform preserves
//!   annotations in every position.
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

/// Assert a `let` with an explicit scalar type annotation is unchanged.
#[test]
fn TypeAnnotationKept() {
	super::assert_unchanged("fn f() { let X: i32 = 5; g(X); }");
}

/// Assert a `let` with an array type annotation is unchanged.
#[test]
fn TypeAnnotatedArrayKept() {
	super::assert_unchanged(
		"fn f(B: &[u8]) { let Nonce: [u8; 4] = B[..4].try_into().unwrap(); \
		 use_nonce(Nonce); }",
	);
}
