//! # DeriveDTO::DTO::Wire::Name::Lower_First: Lower the first character of `Text`.
//!
//! ## Contract
//!
//! - `Fn`: Lower the first character of `Text`.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Wire::Name`; the parent module owns the shared
//!   contract.

/// Lower the first character of `Text`.
pub fn Fn(Text:&str) -> String {

	let mut Chars = Text.chars();

	match Chars.next() {
		Some(First) => First.to_ascii_lowercase().to_string() + Chars.as_str(),

		None => String::new(),
	}
}
