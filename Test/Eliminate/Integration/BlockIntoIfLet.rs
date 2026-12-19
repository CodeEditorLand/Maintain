//! # Maintain::Test::Eliminate::Integration::BlockIntoIfLet: block initialisers are kept
//!
//! ## Contract
//!
//! - `BlockExprIntoIfLetScrutinee`: assert a block-expression initialiser
//!   feeding an `if let` scrutinee is unchanged.
//! - `MUST` keep a block-expression initialiser: a block is not a plain name
//!   (mechanism: `assert_unchanged`).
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

/// Assert a block-expression initialiser into an `if let` scrutinee is
/// unchanged.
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
