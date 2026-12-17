//! # Maintain::Test::Eliminate::Integration::Idempotent
//!
//! ## What this is
//!
//! Integration test: running the transform twice produces no further change
//! and the first-pass output compiles (`Idempotent`).
//!
//! ## What it refuses
//!
//! - Nothing at this level: an assertion failure fails the test.

use Maintain::Eliminate::{Options, Transform};

#[test]
fn Idempotent() {
	let ResolvedOptions = Options::Struct::Default();

	let First = Transform::Preserve::Fn(
		r#"fn f() -> i32 { let X = 5i32; X }"#,
		&ResolvedOptions,
	)
	.unwrap()
	.expect("first pass should produce a change");

	let Second = Transform::Preserve::Fn(&First, &ResolvedOptions).unwrap();

	assert!(Second.is_none(), "second pass must be a no-op:\n{}", First);

	// Compile the first-pass output to prove it is valid Rust.
	let Code =
		format!("#![allow(unused, dead_code, non_snake_case)]\n{}", First);

	super::compile(&Code, "Idempotent__Idempotent");
}
