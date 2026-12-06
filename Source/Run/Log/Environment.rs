//! # Run::Log::Environment: the resolved-environment dump
//!
//! ## What this is
//!
//! The debug dump of every resolved variable, one ` KEY = value` line each,
//! with an empty value printed as `(empty)`.
//!
//! ## What it refuses
//!
//! - A hidden empty value: it prints `(empty)` rather than nothing.
//! - A sorted order: the map's own order is the dump's order.

use std::collections::HashMap;

/// Log every resolved environment variable.
pub fn Fn(Environment:&HashMap<String, String>) {
	use log::debug;

	debug!("Resolved environment variables:");

	for (Key, Value) in Environment {
		let DisplayValue = match Value.is_empty() {
			true => "(empty)",

			false => Value.as_str(),
		};

		debug!(" {} = {}", Key, DisplayValue);
	}
}
