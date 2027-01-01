//! # Code::Entry::Segments: split a line on top-level `;`
//!
//! ## Contract
//!
//! - `Fn(Line:&str) -> Vec<&str>`: split on `;` only outside quotes and
//!   brackets, so snippets keep their semicolons while commands still chain.
//!
//! ## Limits
//!
//! - One leaf of `Code::Entry`; the parent module owns the shared contract.

/// Split on `;` only outside quotes and brackets, so snippets keep their
/// semicolons while commands still chain.
pub(crate) fn Fn(Line: &str) -> Vec<&str> {
	let mut Out: Vec<&str> = Vec::new();

	let mut Start = 0usize;

	let mut Depth: i32 = 0;

	let mut Quote: Option<char> = None;

	let mut Escape = false;

	for (At, Ch) in Line.char_indices() {
		match Quote {
			Some(Open) => {
				match Escape {
					true => Escape = false,

					false => {
						match Ch {
							'\\' => Escape = true,

							_ if Ch == Open => Quote = None,

							_ => {},
						}
					},
				}
			},

			None => {
				match Ch {
					'"' | '\'' | '`' => Quote = Some(Ch),

					'{' | '(' | '[' => Depth += 1,

					'}' | ')' | ']' => Depth -= 1,

					';' if Depth <= 0 => {
						Out.push(&Line[Start..At]);

						Start = At + 1;
					},

					_ => {},
				}
			},
		}
	}

	Out.push(&Line[Start..]);

	Out
}
