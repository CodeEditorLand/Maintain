//! # Oracle::Support::LineOf: the one-based line a byte offset falls on
//!
//! ## Contract
//!
//! - `Fn(Text:&str, At:u32) -> u32`: the one-based line a byte offset falls on.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Support`; the parent module owns the shared contract.

/// The one-based line a byte offset falls on.
pub(crate) fn Fn(Text:&str, At:u32) -> u32 {

	let Index = (At as usize).min(Text.len());

	let mut Line = 1u32;

	for Each in Text.as_bytes()[..Index].iter() {
		match *Each {
			b'\n' => {
				Line += 1;
			},

			_ => {},
		}
	}

	Line
}
