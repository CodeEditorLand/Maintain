//! # DeriveReverse::Reverse::Sender::Scan::Preceding_Chars: The last `Count` characters before `Index`.
//!
//! ## Contract
//!
//! - `Fn`: The last `Count` characters before `Index`.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Sender::Scan`; the parent module owns
//!   the shared contract.

/// The last `Count` characters before `Index`.
pub fn Fn(Text: &str, Index: usize, Count: usize) -> String {
	let Start = Text[..Index]
		.char_indices()
		.rev()
		.nth(Count.saturating_sub(1))
		.map(|(Each, _)| Each)
		.unwrap_or(0);

	Text[Start..Index].to_string()
}
