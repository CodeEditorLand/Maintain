//! # Configuration::Profile::CLI::Present::Print: Print a resolved environment map.
//!
//! ## Contract
//!
//! - `Fn`: Print a resolved environment map.
//!
//! ## Limits
//!
//! - One leaf of `Configuration::Profile::CLI::Present`; the parent module owns
//!   the shared contract.

/// Print a resolved environment map.
pub fn Fn(EnvironmentVariables:&HashMap<String, String>, Indent:&str) {

	println!("\nResolved Environment:");

	let mut SortedEnvironment:Vec<_> = EnvironmentVariables.iter().collect();

	SortedEnvironment.sort_by_key(|(Key, _)| Key.as_str());

	for (Key, Value) in SortedEnvironment {
		println!(
			"{Indent}{:<25} = {}",

			Key,

			(match Value.is_empty() {
				true => "(empty)",

				false => Value,
			})
		);
	}
}

use std::collections::HashMap;
