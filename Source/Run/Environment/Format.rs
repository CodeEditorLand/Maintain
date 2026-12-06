//! # Run::Environment::Format: the display rendering
//!
//! ## What this is
//!
//! The sorted `  KEY = value` rendering of a resolved environment, with an
//! empty value printed as `(empty)`.
//!
//! ## What it refuses
//!
//! - A hidden empty value: it prints `(empty)`.
//! - An unsorted list: the rendering is sorted by key.

use std::collections::HashMap;

/// Render a resolved environment for display.
pub fn Fn(Environment:&HashMap<String, String>) -> String {
	let mut Lines:Vec<String> = Environment
		.iter()
		.map(|(Key, Value)| {
			let DisplayValue = match Value.is_empty() {
				true => "(empty)".to_string(),

				false => Value.clone(),
			};

			format!("  {} = {}", Key, DisplayValue)
		})
		.collect();

	Lines.sort();

	Lines.join("\n")
}
