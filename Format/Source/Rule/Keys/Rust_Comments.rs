//! # Format::Rule::Keys::Rust_Comments: the comment ranges of one Rust source, from the rust-analyzer `syntax` crate's lossless tree
//!
//! ## Contract
//!
//! - `Fn`: the comment ranges of one Rust source, from the rust-analyzer
//!   `syntax` crate's lossless tree.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Keys`; the parent module owns the shared
//!   contract.

/// The comment ranges of one Rust source, from the rust-analyzer `syntax`
/// crate's lossless tree.
pub fn Fn(Source: &str) -> Vec<(usize, usize)> {
	let Parsed =
		syntax::SourceFile::parse(Source, syntax::Edition::Edition2024);

	let Tree = Parsed.syntax_node();

	let mut Out: Vec<(usize, usize)> = Vec::new();

	for Each in Tree.descendants_with_tokens() {
		match Each.into_token() {
			Some(Token) => {
				match Token.kind() {
					syntax::SyntaxKind::COMMENT => {
						let Range = Token.text_range();

						Out.push((
							u32::from(Range.start()) as usize,
							u32::from(Range.end()) as usize,
						));
					},

					_ => {},
				}
			},

			None => {},
		}
	}

	Out
}
