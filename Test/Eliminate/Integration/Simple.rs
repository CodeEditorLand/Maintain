//! Integration test: plain literal inlined at its single use site.
//! Compile target: fn f() { println!("{}", 5); }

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
		r#"fn f() { let X = 5; println!("{}", X); }"#,
		r#"fn f() { println!("{}", 5); }"#,
		"",
		"Simple__SimpleInline",
	);
}
