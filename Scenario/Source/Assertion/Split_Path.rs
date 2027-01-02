//! # Scenario::Assertion::Split_Path: one helper leaf of the assertion evaluator
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Split_Path` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Splits a path on dots outside brackets.
pub(super) fn Fn(Text: &str) -> Vec<String> {
	let mut Segments: Vec<String> = Vec::new();

	let mut Current = String::new();

	let mut Depth = 0usize;

	for Character in Text.chars() {
		match Character {
			'[' => {
				Depth += 1;

				Current.push(Character);
			},

			']' => {
				Depth = Depth.saturating_sub(1);

				Current.push(Character);
			},

			'.' if Depth == 0 => {
				if !Current.is_empty() {
					Segments.push(std::mem::take(&mut Current));
				}
			},

			_ => Current.push(Character),
		}
	}

	if !Current.is_empty() {
		Segments.push(Current);
	}

	Segments
}

