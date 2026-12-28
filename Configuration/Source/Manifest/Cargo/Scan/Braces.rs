//! # Manifest::Cargo::Scan::Braces: The inline tables a line opens and does not close.
//!
//! ## Contract
//!
//! - `Fn`: The inline tables a line opens and does not close.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::Cargo::Scan`; the parent module owns the shared
//!   contract.

/// The inline tables a line opens and does not close.
///
/// Braces inside a quoted string do not count, and neither does an escaped
/// quote, so a feature name carrying either cannot be mistaken for the end
/// of the table that declares it.
pub fn Fn(Line:&str) -> i32 {

	let mut Depth = 0i32;

	let mut Quoted = false;

	let mut Escaped = false;

	for Each in Line.chars() {
		if Escaped {
			Escaped = false;

			continue;
		}

		match Each {
			'\\' => {
				if Quoted {
					Escaped = true;
				}
			},

			crate::Manifest::Cargo::Scan::Quote::Const => Quoted = !Quoted,

			'{' => {
				if !Quoted {
					Depth += 1;
				}
			},

			'}' if !Quoted => {
				Depth -= 1;
			},

			_ => {},
		}
	}

	Depth
}
