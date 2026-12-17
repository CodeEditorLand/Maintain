//! # Maintain::Test::Eliminate::Integration::BlockIntoIfLet
//!
//! ## What this is
//!
//! Integration test: a block expression initialiser is kept - a block is not a
//! plain name (`BlockExprIntoIfLetScrutinee`).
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
fn BlockExprIntoIfLetScrutinee() {
	super::assert_unchanged(
		r#"fn f(key: &str) -> Option<String> {
            let MaybePrimary = {
                let v = vec!["alpha".to_string(), "beta".to_string()];

                v.iter().find(|s| s.as_str() == key).cloned()
            };
            if let Some(PrimaryHandle) = MaybePrimary {
                Some(PrimaryHandle)
            } else {
                None
            }
        }"#,
	);
}
