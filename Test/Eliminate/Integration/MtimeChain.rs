//! # Maintain::Test::Eliminate::Integration::MtimeChain
//!
//! ## What this is
//!
//! Integration test: a method-chain initialiser is kept - a method call is not
//! a plain name (`MtimeChainIntoStructField`); a multi-use value is kept with
//! nothing inlined (`MultiUseDataKept`).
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
fn MtimeChainIntoStructField() {
	super::assert_unchanged(
		r#"fn stat(data: &[u64]) -> Report {
            let MTime = data
                .iter()
                .copied()
                .filter(|x| *x > 0)
                .max()
                .unwrap_or(0);
            Report {
                count: data.len() as u64,
                mtime: MTime,
            }
        }"#,
	);
}

/// `Metadata` is multi-use (count + is_file + mtime chain); nothing is inlined.
#[test]
fn MultiUseDataKept() {
	super::assert_unchanged_and_compiles(
		r#"fn stat2(data: &[u64]) -> Report2 {
            Report2 {
                count: data.len() as u64,
                max:   data.iter().copied().max().unwrap_or(0),
                sum:   data.iter().copied().sum(),
            }
        }"#,
		"struct Report2 { count: u64, max: u64, sum: u64 }",
		"MtimeChain__MultiUseDataKept",
	);
}
