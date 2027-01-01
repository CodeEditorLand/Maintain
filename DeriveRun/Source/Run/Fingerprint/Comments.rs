//! # DeriveRun::Run::Fingerprint::Comments: The comment text of one source, in order, with the code removed.
//!
//! ## Contract
//!
//! - `Fn`: The comment text of one source, in order, with the code removed.
//!
//! ## Limits
//!
//! - One leaf of `DeriveRun::Run::Fingerprint`; the parent module owns the shared
//!   contract.

/// The comment text of one source, in order, with the code removed.
///
/// The rust-analyzer `syntax` crate's lossless tree yields every comment
/// token, so a line beginning with `*` is never mistaken for documentation
/// and a `//` inside a string or block comment is never read as a comment.
pub fn Fn(Text:&str) -> String {

	let Parsed = syntax::SourceFile::parse(Text, syntax::Edition::Edition2024);

	let Tree = Parsed.syntax_node();

	let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

	for Each in Tree.descendants_with_tokens() {
		let Some(Token) = Each.into_token() else {
			continue;
		};

		if Token.kind() != syntax::SyntaxKind::COMMENT {
			continue;
		}

		if !Style::Keys::Rule::Own_Line::Fn(
			Text,

			u32::from(Token.text_range().start()) as usize,
		) {
			continue;
		}

		for Line in Token.text().lines() {
			Out.Line(Line.trim_start());
		}
	}

	Out.Finish()
}
