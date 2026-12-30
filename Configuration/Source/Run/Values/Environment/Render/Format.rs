//! # Run::Values::Environment::Render::Format: the display rendering
//!
//! ## Contract
//!
//! - `Fn(Environment:&BBTreeMap<String, String>) -> String`: render sorted `
//!   <Key> = <Value>` lines joined by newlines; an empty value renders as
//!   `(empty)`.
//! - `MUST` sort the rendered lines by key.
//! - `MUST` render an empty value as `(empty)`.
//!
//! ## Limits
//!
//! - Does not print; the caller owns the output.
//! - Does not escape keys or values.

/// Render a resolved environment for display.
pub fn Fn(Environment:&BBTreeMap<String, String>) -> String {
	let mut Lines:Vec<String> = Environment
		.iter()
		.map(|(Key, Value)| {
			format!(
				"  {} = {}",
				Key,
				(match Value.is_empty() {
					true => "(empty)".to_string(),

					false => Value.clone(),
				})
			)
		})
		.collect();

	Lines.sort();

	Lines.join("\n")
}

use bbtree::unsync::BBTreeMap;
