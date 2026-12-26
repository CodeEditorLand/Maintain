//! # CLI::Eliminate::Format: render a reformatted file in the repository's style
//!
//! ## Contract
//!
//! - `Fn(Source:&str) -> Option<String>`: apply
//!   `Format::Rule::Blank::Rust::Transform::Fn` to `Source`, then pipe the
//!   result through `rustfmt --edition 2024 --config-path
//!   <LandRoot>/rustfmt.toml --emit stdout` in the Land root, returning the
//!   formatted text only on exit code 0 with non-empty stdout.
//! - `MUST` read the config from the Land root's `rustfmt.toml` (mechanism:
//!   `Runtime::Root::Fn::Fn`).
//! - Refuses a missing root, a non-UTF-8 config path, a missing `rustfmt`, a
//!   non-zero exit and empty stdout by returning `None` (mechanism: `Option`/
//!   `?` and `match`).
//!
//! ## Limits
//!
//! - Returns `None` rather than an error; the caller keeps the inlined text.
//! - Does not fall back to `prettyplease` or a different formatter.
//!
//! Because: the tree has one formatter and one order - blanks first, then
//! `rustfmt` - and piping the inlined text through the same two steps keeps a
//! rewritten file indistinguishable from a formatted one.

/// Format `Source` with the Land blank rule and `rustfmt.toml`, or return
/// `None`.
///
/// Returns `None` when the Land root cannot be resolved, the config path is
/// not UTF-8, `rustfmt` cannot run, or its exit code is non-zero or its
/// output is empty.
pub fn Fn(Source:&str) -> Option<String> {

	let Root = crate::Runtime::Root::Fn::Fn().ok()?;

	let Config = Root.join("rustfmt.toml");

	let ConfigText = Config.to_str()?;

	let Prepared = crate::Format::Rule::Blank::Rust::Transform::Fn(Source);

	let Done = Pipe::Fn(
		"rustfmt",

		&["--edition", "2024", "--config-path", ConfigText, "--emit", "stdout"],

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

use crate::Runtime::Command::Pipe;
