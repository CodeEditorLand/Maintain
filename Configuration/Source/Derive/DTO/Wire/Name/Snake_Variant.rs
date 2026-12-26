//! # Derive::DTO::Wire::Name::Snake_Variant: The serde `snake_case` variant rule.
//!
//! ## Contract
//!
//! - `Fn`: The serde `snake_case` variant rule.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Wire::Name`; the parent module owns the shared
//!   contract.

/// The serde `snake_case` variant rule.
pub(crate) fn Fn(Text:&str) -> String {

	let mut Out = String::new();

	for (Index, Each) in Text.char_indices() {
		if Index > 0 && Each.is_uppercase() {
			Out.push('_');
		}

		Out.push(Each.to_ascii_lowercase());
	}

	Out
}
