//! # Eliminate::Format: render a reformatted file in the repository's style
//!
//! ## What this is
//!
//! The two steps the repository's Rust format pass runs: the blank-line rule
//! (`Format::Blank::Rust`) first, then `rustfmt` with the Land
//! `rustfmt.toml` on standard input.
//!
//! ## Why it exists
//!
//! `prettyplease` is the renderer the AST transform produces, and it has no
//! style configuration. The tree already has one formatter and one order -
//! blanks first, then `rustfmt`, so `rustfmt` decides where a blank survives -
//! and piping the inlined text through the same two steps keeps a rewritten
//! file indistinguishable from a formatted one and keeps `--Reformat` usable
//! over Land without a follow-up formatting pass.
//!
//! ## What it refuses
//!
//! - A missing formatter: `None` leaves the inlined text in place.
//! - A failed format: `None` leaves the inlined text in place.
//! - A guessed config: the config is the Land root's `rustfmt.toml`, and
//!   without a root there is no formatting.

use crate::Runtime::Command::Pipe;

/// Format `Source` with the Land blank rule and `rustfmt.toml`, or return
/// `None`.
pub fn Fn(Source:&str) -> Option<String> {
	let Root = crate::Runtime::Root::Resolve::Fn().ok()?;

	let Config = Root.join("rustfmt.toml");

	let ConfigText = Config.to_str()?;

	let Prepared = crate::Format::Blank::Rust::Transform(Source);

	let Done = Pipe::Fn(
		"rustfmt",
		&[
			"--edition",
			"2024",
			"--config-path",
			ConfigText,
			"--emit",
			"stdout",
		],
		&Root,
		&Prepared,
	)
	.ok()?;

	match Done.Code {
		0 => {
			match Done.Stdout.trim().is_empty() {
				true => None,

				false => Some(Done.Stdout),
			}
		},

		_ => None,
	}
}
