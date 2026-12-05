//! # Eliminate::Transform::Patch::Range: a statement's whole line
//!
//! ## What this is
//!
//! Widen a statement's span to the line it sits on: back to the previous
//! newline, and forward past the next one.
//!
//! ## Why it exists
//!
//! Deleting a binding's span alone would leave the indentation and the
//! newline behind, which is a blank line in the output. The line is the
//! unit the author wrote, so the line is the unit that goes.
//!
//! ## What it refuses
//!
//! - A partial line: the leading whitespace is included.
//! - A lost newline: the trailing newline is included when present.
//! - A guess: a statement with no span is `None`.
//!
//! Implementation detail: `StmtSpan` joins a statement's first and last
//! token spans and is the only reader of that join.

use proc_macro2::Span;
use quote::ToTokens;
use syn::Stmt;

/// The byte range of the whole line a statement sits on.
pub fn Fn(Stmt:&Stmt, Source:&str) -> Option<(usize, usize)> {
	let LocalSpan = StmtSpan(Stmt)?;

	let (Start, End) = super::Span::Fn(LocalSpan, Source)?;

	let Bytes = Source.as_bytes();

	let mut LineEnd = End;

	while LineEnd < Bytes.len() && Bytes[LineEnd] != b'\n' {
		LineEnd += 1;
	}

	match LineEnd < Bytes.len() && Bytes[LineEnd] == b'\n' {
		true => LineEnd += 1,

		false => {},
	}

	let mut LineStart = Start;

	while LineStart > 0 && Bytes[LineStart - 1] != b'\n' {
		LineStart -= 1;
	}

	Some((LineStart, LineEnd))
}

/// The span covering a statement's first and last token.
fn StmtSpan(Stmt:&Stmt) -> Option<Span> {
	let mut Tokens = proc_macro2::TokenStream::new();

	Stmt.to_tokens(&mut Tokens);

	let Trees:Vec<_> = Tokens.into_iter().collect();

	match Trees.is_empty() {
		true => return None,

		false => {},
	}

	let First = Trees.first()?.span();

	let Last = Trees.last()?.span();

	First.join(Last)
}
