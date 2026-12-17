//! # Maintain::Test::Eliminate::Integration::MatchScrutinee
//!
//! ## What this is
//!
//! Integration test: method-call and match initialisers are kept - neither is
//! a plain name (`OptionBindingIntoMatchScrutinee`,
//! `MatchArmWithEarlyReturnInlined`).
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
fn OptionBindingIntoMatchScrutinee() {
	super::assert_unchanged(
		r#"fn f(items: &[u64]) -> Result<u64, String> {
            let TermID = items.iter().copied().find(|x| *x > 0);
            match TermID {
                Some(ID) if ID > 0 => Ok(ID),
                _ => Err("invalid id".into()),
            }
        }"#,
	);
}

#[test]
fn MatchArmWithEarlyReturnInlined() {
	super::assert_unchanged(
		r#"fn f(x: Option<i32>) -> Result<i32, ()> {
            let Key = match x {
                Some(K) => K,
                None => return Ok(0),
            };
            Ok(Key * 2)
        }"#,
	);
}
