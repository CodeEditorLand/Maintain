//! # ServiceGraph::RustSource: byte-offset slices from `syn` spans
//!
//! ## Contract
//!
//! - `New(Text)`: index the line starts of `Text`.
//! - `Slice(Span) -> &str`: the original source text covered by a
//!   `proc_macro2::Span` (1-based line, byte column), used to report provider
//!   expressions and type text exactly as authored.
//! - `Collapse(Span) -> String`: the same text with whitespace runs collapsed
//!   to one space and trimmed.
//!
//! ## Limits
//!
//! - Relies on `proc-macro2`'s `span-locations` feature (declared by Maintain's
//!   `proc-macro2` dependency); an out-of-range span yields an empty slice.

/// A parsed Rust source text with its line-start byte offsets.
pub struct ServiceGraphRustSource<'a> {

	pub Text: &'a str,

	pub Lines: Vec<usize>,
}

impl<'a> ServiceGraphRustSource<'a> {

	/// Index the line starts of `Text`.
	pub fn New(Text: &'a str) -> Self {
		let mut Lines = vec![0usize];

		for (Index, Byte) in Text.bytes().enumerate() {
			if Byte == b'\n' {
				Lines.push(Index + 1);
			}
		}

		Self { Text, Lines }
	}

	/// The original text covered by `Span`.
	pub fn Slice(&self, Span: proc_macro2::Span) -> &'a str {
		let Start = Span.start();

		let End = Span.end();

		let StartByte = self
			.Lines
			.get(Start.line.saturating_sub(1))
			.copied()
			.unwrap_or(0)
			.saturating_add(Start.column);

		let EndByte = self
			.Lines
			.get(End.line.saturating_sub(1))
			.copied()
			.unwrap_or(0)
			.saturating_add(End.column);

		self.Text.get(StartByte..EndByte).unwrap_or("")
	}

	/// The text covered by `Span`, whitespace collapsed and trimmed.
	pub fn Collapse(&self, Span: proc_macro2::Span) -> String {
		self.Slice(Span).split_whitespace().collect::<Vec<_>>().join(" ")
	}
}
