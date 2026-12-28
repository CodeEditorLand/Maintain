//! # Derive::DTO::Wire::Name::Pascal_Field: The serde `PascalCase` field rule.
//!
//! ## Contract
//!
//! - `Fn`: The serde `PascalCase` field rule.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Wire::Name`; the parent module owns the shared
//!   contract.

/// The serde `PascalCase` field rule.
pub(crate) fn Fn(Text:&str) -> String {

	let mut Out = String::new();

	let mut Capitalize = true;

	for Each in Text.chars() {
		if Each == '_' {
			Capitalize = true;
		} else if Capitalize {
			Out.push(Each.to_ascii_uppercase());

			Capitalize = false;
		} else {
			Out.push(Each);
		}
	}

	Out
}
