//! # DeriveReverse::Reverse::Sender::Scan::Preceding_Assignment: Finds the last `let <Variable> = <rhs>;` before `Before`.
//!
//! ## Contract
//!
//! - `Fn`: Finds the last `let <Variable> = <rhs>;` before `Before`.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Sender::Scan`; the parent module owns
//!   the shared contract.

/// Finds the last `let <Variable> = <rhs>;` before `Before`.
pub fn Fn(
	Text: &str,

	Variable: &str,

	Before: usize,
) -> Option<(usize, String)> {
	let Source = format!(
		r"let\s+{}\s*(?::[^=]+)?=\s*([\s\S]*?);",
		regex::escape(Variable)
	);

	let Pattern = Hosted::Regex::Compile::Fn(&Source).ok()?;

	let mut Found: Option<(usize, String)> = None;

	for Each in Pattern.captures_iter(Text) {
		let Whole = Each.get(0)?;

		if Whole.start() >= Before {
			break;
		}

		let Value = Each.get(1)?.as_str().trim().to_string();

		Found = Some((Whole.start(), Value));
	}

	Found
}
