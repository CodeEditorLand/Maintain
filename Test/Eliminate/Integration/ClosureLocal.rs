//! # Maintain::Test::Eliminate::Integration::ClosureLocal: closure-local initialisers are kept
//!
//! ## Contract
//!
//! - `ClosureLocalBindingsInlined`: assert call, method-call and macro
//!   initialisers inside a closure body are unchanged.
//! - `MUST` keep them: none is a plain name (mechanism: `assert_unchanged`).
//!
//! ## Limits
//!
//! - Does not compile the snippet; the assertion is textual only.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

/// Assert call, method-call and macro initialisers in a closure are unchanged.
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
