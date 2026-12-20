//! # Run::Environment::Format: the display rendering
//!
//! ## Contract
//!
//! - `Fn(Environment:&HashMap<String, String>) -> String`: render sorted `
//!   <Key> = <Value>` lines joined by newlines; an empty value renders as
//!   `(empty)`.
//! - `MUST` sort the rendered lines by key.
//! - `MUST` render an empty value as `(empty)`.
//!
//! ## Limits
//!
//! - Does not print; the caller owns the output.
//! - Does not escape keys or values.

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
