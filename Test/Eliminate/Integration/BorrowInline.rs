//! # Maintain::Test::Eliminate::Integration::BorrowInline
//!
//! ## What this is
//!
//! Integration test: a borrow initialiser (`&FOO`) is a plain reference and is
//! inlined; a method-call initialiser (`Base.join(...)`) is kept
//! (`BorrowInlined`, `BorrowOfInlineExprCompiles`).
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
fn BorrowInlined() {
	super::assert_eliminates_and_compiles(
		"fn f() { let X = &FOO; bar(X); }",
		"fn f() { bar(&FOO); }",
		"static FOO: i32 = 0; fn bar(_: &i32) {}",
		"BorrowInline__BorrowInlined",
	);
}

#[test]
fn BorrowOfInlineExprCompiles() {
	super::assert_unchanged(
		r#"
            use std::path::PathBuf;
            pub fn Fn(Base: &PathBuf) -> std::io::Result<()> {
                let Directory = Base.join("window1");

                std::fs::create_dir_all(&Directory)?;

                Ok(())
            }
        "#,
	);
}
