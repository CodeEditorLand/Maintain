//! # Maintain::Test::Eliminate::Integration::TypeAnnotation
//!
//! ## What this is
//!
//! Integration test: a typed `let` binding is kept, because the annotation is
//! not carried to the use site (`TypeAnnotationKept`,
//! `TypeAnnotatedArrayKept`).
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
fn TypeAnnotationKept() {
	super::assert_unchanged("fn f() { let X: i32 = 5; g(X); }");
}

#[test]
fn TypeAnnotatedArrayKept() {
	super::assert_unchanged(
		"fn f(B: &[u8]) { let Nonce: [u8; 4] = B[..4].try_into().unwrap(); \
		 use_nonce(Nonce); }",
	);
}
