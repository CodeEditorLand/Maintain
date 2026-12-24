//! # Codegen::Output::Transport::Rust::Quote: quote one string literal
//!
//! ## Contract
//!
//! - `Fn(Value:&str) -> String`: quote one string as a Rust or TypeScript
//!   string literal.

/// Quote one string as a Rust or TypeScript string literal.
pub fn Fn(Value:&str) -> String {
	let mut Out = String::with_capacity(Value.len() + 2);

	Out.push('"');

	for Each in Value.chars() {
		match Each {
			'\\' => Out.push_str("\\\\"),

			'"' => Out.push_str("\\\""),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			_ => Out.push(Each),
		}
	}

	Out.push('"');

	Out
}
