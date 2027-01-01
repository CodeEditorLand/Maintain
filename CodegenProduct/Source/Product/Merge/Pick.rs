//! # CodegenProduct::Product::Merge::Pick: one value from the resolved environment
//!
//! ## Contract
//!
//! - `Fn(Environment, Key, Fallback) -> &str`: one value from the resolved
//!   environment, or the fallback when the key is absent or empty.
//!
//! ## Limits
//!
//! - Returns the fallback for an empty value.

/// One value from the resolved environment, or the fallback.
pub fn Fn<'a>(
	Environment: &'a BBTreeMap<String, String>,

	Key: &str,

	Fallback: &'a str,
) -> &'a str {
	match Environment.get(Key) {
		Some(Value) if !Value.is_empty() => Value.as_str(),

		_ => Fallback,
	}
}

use bbtree::unsync::BBTreeMap;
