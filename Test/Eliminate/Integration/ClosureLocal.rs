//! # Maintain::Test::Eliminate::Integration::ClosureLocal
//!
//! ## What this is
//!
//! Integration test: call/method/macro initialisers inside a closure body are
//! kept - none is a plain name (`ClosureLocalBindingsInlined`).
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
fn ClosureLocalBindingsInlined() {
	super::assert_unchanged(
		r#"fn f(items: &[u32]) -> Vec<Item> {
            items
                .iter()
                .map(|val| {
                    let Handle = val.to_string();

                    let Label = format!("item-{}", val);

                    Item { handle: Handle, label: Label }
                })
                .collect()
        }"#,
	);
}
