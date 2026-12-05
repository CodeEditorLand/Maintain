
//! # Eliminate::Transform::StmtToText: a statement's canonical text
//!
//! ## What this is
//!
//! Render one statement by wrapping it in a dummy function body, unparsing
//! that file with `prettyplease`, and stripping the wrapper's indentation.
//!
//! ## Why it exists
//!
//! The preserve path locates a statement in the original text by searching
//! for its canonical spelling, so both the old and the new form must be
//! rendered the same way. The wrapper is what gives `prettyplease` a legal
//! file to print.
//!
//! ## What it refuses
//!
//! - A reindented result: one leading tab or four spaces is stripped.
//! - A guessed delimiter: the text between the first `{` and the last `}`.
//! - A panic: an unparsable statement falls back to the whole rendering.

/// The canonical text of one statement, relative to its own indentation.
pub fn Fn(Stmt:&syn::Stmt) -> String {
	use quote::quote;

	let Wrapped:syn::File = syn::parse_quote! { fn __d() { #Stmt } };

	let Full = prettyplease::unparse(&Wrapped);

	// The rendering is `fn __d() {` then the statement, then `}`.
	match (Full.find('{'), Full.rfind('}')) {
		(Some(Open), Some(Close)) => {
			let Inner = Full[Open + 1..Close].trim_matches('\n');

			Inner
				.lines()
				.map(|Line| {
					Line.strip_prefix('\t')
						.or_else(|| Line.strip_prefix("    "))
						.unwrap_or(Line)
				})
				.collect::<Vec<_>>()
				.join("\n")
		},

		_ => Full,
	}
}
