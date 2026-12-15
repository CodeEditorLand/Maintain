//! # Runtime::Template: a file that ships as text, with named holes
//!
//! ## What this is
//!
//! Two functions over one idea: a generated file is a static document with
//! `{{Name}}` holes, and rendering fills them or refuses. `Render` fills,
//! `Write` stores the result only when its bytes changed.
//!
//! ## Why it exists
//!
//! A `format!` string is a file nobody can read: the newlines are escapes, the
//! indentation is load-bearing, and a comment that explains the document ends
//! up as a Rust comment about a Rust string. Keeping the document as a
//! `.template` file beside the module that renders it means the artefact is
//! reviewable as the artefact, and the only thing the generator owns is the
//! holes.
//!
//! Neither of Topcoat's two layers is a text template engine, and both were
//! checked rather than assumed: `topcoat::view` is the compile-time `view!`
//! macro, which emits Rust view trees and has no function that takes a string
//! and returns a string; `topcoat::asset` is the browser-asset pipeline
//! (`Asset(&'static [u8])`, `AssetId`, a manifest) for files a page fetches,
//! not for a build artefact. So the seam is this one, and it is deliberately
//! the smallest thing that can be correct.
//!
//! ## What it refuses
//!
//! - A hole nobody filled: the render fails and names the hole, because the
//!   alternative is a container file that starts a process on `{{Port}}`.
//! - A shell variable read as a hole: the marker is doubled, so `${HOME}` in a
//!   Dockerfile or a shell script is text and stays text.
//! - A substituted value read as a template: the scan is one pass over the
//!   source, so a value that itself carries braces is inserted verbatim.
//! - A write that changes nothing: `Write` answers whether the bytes moved, so
//!   a generator can report `skipped` instead of claiming a write it did not
//!   do.
//! - A second substitution syntax: one spelling, so a reader of a template
//!   knows what every brace in it means.

use std::path::Path;

/// Fill every `{{Name}}` hole in `Text`, or name the first one with no value.
pub fn Render(Text:&str, Fields:&[(&str, &str)]) -> Result<String, String> {
	let mut Out = String::with_capacity(Text.len());

	let mut At = 0usize;

	while At < Text.len() {
		let Rest = &Text[At..];

		if let Some(Inner) = Rest.strip_prefix("{{") {
			if let Some((Name, After)) = Hole(Inner) {
				match Fields.iter().find(|(Key, _)| *Key == Name) {
					Some((_, Value)) => {
						Out.push_str(Value);
					},

					None => {
						return Err(format!(
							"template hole `{{{{{Name}}}}}` has no value"
						));
					},
				}

				At = Text.len() - After.len();

				continue;
			}
		}

		let Ch = Rest.chars().next().unwrap_or_default();

		Out.push(Ch);

		At += Ch.len_utf8();
	}

	Ok(Out)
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

/// The name of a hole at the head of `Inner`, and what follows its closing
/// braces, when one is there.
fn Hole<'A>(Inner:&'A str) -> Option<(&'A str, &'A str)> {
	let mut End = 0usize;

	for Ch in Inner.chars() {
		match Ch.is_ascii_alphanumeric() || Ch == '_' {
			true => End += Ch.len_utf8(),

			false => break,
		}
	}

	// An empty name is not a hole: `{{}}` is text.
	match End {
		0 => None,

		_ => {
			let After = Inner[End..].strip_prefix("}}")?;

			Some((&Inner[..End], After))
		},
	}
}

#[cfg(test)]
mod Tests {
	use super::Render;

	#[test]
	fn Fills_Every_Hole_From_Its_Value() {
		let Text = "ENV PORT={{Port}}\nEXPOSE {{Port}}\n";

		let Done =
			Render(Text, &[("Port", "3000")]).expect("the hole has a value");

		assert_eq!(Done, "ENV PORT=3000\nEXPOSE 3000\n");
	}

	#[test]
	fn Leaves_A_Shell_Variable_As_Text() {
		let Text = "RUN echo ${HOME} and $PORT\n";

		let Done = Render(Text, &[]).expect("no holes");

		assert_eq!(Done, Text);
	}

	#[test]
	fn Refuses_A_Hole_With_No_Value() {
		let Cause = Render("EXPOSE {{Port}}\n", &[]).expect_err("no value");

		assert!(Cause.contains("Port"), "{Cause}");
	}

	#[test]
	fn Inserts_A_Value_Without_Rendering_It() {
		let Done =
			Render("{{Outer}}", &[("Outer", "{{Inner}}")]).expect("one pass");

		assert_eq!(Done, "{{Inner}}");
	}
}
