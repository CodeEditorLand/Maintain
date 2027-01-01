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
pub fn Fn(EnvironmentVariables:&BBTreeMap<String, String>, Indent:&str) {

	println!("\nResolved Environment:");

	for (Key, Value) in EnvironmentVariables {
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

use bbtree::unsync::BBTreeMap;
