//! # Maintain::Test::Eliminate::Integration::MatchScrutinee: method-call and match initialisers stay unchanged
//!
//! ## Contract
//!
//! - `assert_unchanged(<Input>)`: the Eliminate transform returns no
//!   replacement for a `let` bound to a method call or a `match` expression.
//! - `MUST` keep the `OptionBindingIntoMatchScrutinee` and
//!   `MatchArmWithEarlyReturnInlined` snippets unchanged because neither
//!   initialiser is a plain name.
//!
//! ## Limits
//!
//! - Proves only these two snippets; it does not prove the transform never
//!   rewrites a scrutinee elsewhere.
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

/// Assert a `let` bound to a method call used as a `match` scrutinee is
/// unchanged.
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

/// Assert a `let` bound to a `match` whose arm returns early is unchanged.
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
