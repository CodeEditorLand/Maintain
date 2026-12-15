//! # Runtime::Template: a file that ships as text, with named holes
//!
//! ## What this is
//!
//! Two functions over one idea: a generated file is a static document with
//! `{Name}` holes, and rendering fills them or refuses. `Render` fills,
//! `Write` stores the result only when its bytes changed.
//!
//! ## Why it exists
//!
//! A `format!` string is a file nobody can read: the newlines are escapes, the
//! indentation is load-bearing, and a comment that explains the document ends
//! up as a Rust comment about a Rust string. Keeping the document as a `.template`
//! file beside the module that renders it means the artefact is reviewable as
//! the artefact, and the only thing the generator owns is the holes.
//!
//! Topcoat has no runtime parser to borrow here: its view layer is a
//! compile-time macro (`view!`) that emits Rust, not a function that takes a
//! string and returns a string. So the seam is this one, and it is deliberately
//! the smallest thing that can be correct - a named hole is `{Name}`, and a hole
//! nothing filled is a refusal rather than a file shipped with `{Port}` in it.
//!
//! ## What it refuses
//!
//! - A hole nobody filled: the render fails and names the hole, because the
//!   alternative is a container file that starts a process on `{Port}`.
//! - A write that changes nothing: `Write` answers whether the bytes moved, so
//!   a generator can report `skipped` instead of claiming a write it did not do.
//! - A second substitution syntax: one spelling, so a reader of a template knows
//!   what every brace in it means.

use std::path::Path;

/// Fill every `{Name}` hole in `Text`, or name the first one left unfilled.
pub fn Render(Text:&str, Fields:&[(&str, &str)]) -> Result<String, String> {
	let mut Out = String::with_capacity(Text.len());

	for (Name, Value) in Fields {
		Out = Text.replace(&format!("{{{}}}", Name), Value);
	}

	let Out = match Fields.is_empty() {
		true => Text.to_string(),

		false => Out,
	};

	match Unfilled(&Out) {
		Some(Hole) => Err(format!("template hole `{{{Hole}}}` has no value")),

		None => Ok(Out),
	}
}

/// Write one generated file, and answer whether its bytes changed.
pub fn Write(At:&Path, Text:&str) -> Result<bool, String> {
	match std::fs::read_to_string(At) {
		Ok(Existing) if Existing == Text => Ok(false),

		_ => {
			std::fs::write(At, Text)
				.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

			Ok(true)
		},
	}
}

/// The first `{Name}` hole left in `Text`, when one is.
fn Unfilled(Text:&str) -> Option<String> {
	let Bytes = Text.as_bytes();

	let mut At = 0usize;

	while At < Bytes.len() {
		match Bytes[At] {
			b'{' => {
				let mut End = At + 1;

				while End < Bytes.len()
					&& (Bytes[End].is_ascii_alphanumeric()
						|| Bytes[End] == b'_')
				{
					End += 1;
				}

				match Bytes.get(End) {
					Some(b'}') if End > At + 1 => {
						return Some(Text[At + 1..End].to_string());
					},

					_ => {
						At = End;
					},
				}
			},

			_ => {
				At += 1;
			},
		}
	}

	None
}
