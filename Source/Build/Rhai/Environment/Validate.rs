//! # Build::Rhai::Environment::Validate: which required variables are absent
//!
//! ## What this is
//!
//! Compares a resolved environment map against a list of required names and
//! returns the ones that are missing.
//!
//! ## Why it exists
//!
//! A profile may declare a variable a build cannot run without. One check
//! means every caller reports the same list in the same order, so a fix is
//! the same fix everywhere.
//!
//! ## What it refuses
//!
//! - A partial answer: every missing name is returned.
//! - An empty name: an absent value and an empty value are different.
//! - A panic: the answer is a result.

use std::collections::HashMap;

/// The names in `Required` that `EnvironmentVariables` does not carry.
pub fn Fn(
	EnvironmentVariables:&HashMap<String, String>,

	Required:&[&str],
) -> Result<(), Vec<String>> {
	let Missing:Vec<String> = Required
		.iter()
		.filter(|Name| !EnvironmentVariables.contains_key(&Name.to_string()))
		.map(|Name| Name.to_string())
		.collect();

	match Missing.is_empty() {
		true => Ok(()),

		false => Err(Missing),
	}
}
