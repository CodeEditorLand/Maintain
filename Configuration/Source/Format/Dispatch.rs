//! # Format::Dispatch: which pass owns one file, from its extension
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Option<Kind::Enum>`: the pass that owns the file's
//!   extension, matched case-insensitively, or `None` when no row claims it.
//! - `MUST` map each extension to exactly one `Kind::Enum` through the `Owned`
//!   table (mechanism: one `(extension, pass)` row per extension).
//! - `MUST NOT` open the file; the decision reads the extension only
//!   (mechanism: `Path::extension`).
//!
//! ## Limits
//!
//! - Does not decide whether the file is text, generated or excluded; those are
//!   `Generated`, `Tree` and each pass's own fence.
//! - Has no row for `Dos2Unix`; `Tree` adds the line-ending rule to every
//!   target beside whichever formatter owns it.
//! - Does not fall back to a default pass for an unclaimed extension.
//!
//! Implementation detail: `Owned` is the table, used only by `Fn`.

use std::path::Path;

use crate::Format::Kind;

/// Every extension a formatter owns, and the pass that owns it.
///
/// The Prettier rows are the set its configuration and ignore file already
/// cover: the markup and template extensions, the styles, the JSON family,
/// TOML, YAML and the two Markdown extensions. A Markdown file also
/// receives the native table pass, which `Tree` adds beside this one so the
/// tables are normalised before Prettier reads the prose.
const Owned:[(&str, Kind::Enum); 27] = [
	("sh", Kind::Enum::Shell),

	("bash", Kind::Enum::Shell),

	("zsh", Kind::Enum::Shell),

	("rs", Kind::Enum::Rust),

	("ts", Kind::Enum::Prettier),

	("tsx", Kind::Enum::Prettier),

	("mts", Kind::Enum::Prettier),

	("cts", Kind::Enum::Prettier),

	("js", Kind::Enum::Prettier),

	("jsx", Kind::Enum::Prettier),

	("mjs", Kind::Enum::Prettier),

	("cjs", Kind::Enum::Prettier),

	("json", Kind::Enum::Prettier),

	("jsonc", Kind::Enum::Prettier),

	("css", Kind::Enum::Prettier),

	("scss", Kind::Enum::Prettier),

	("html", Kind::Enum::Prettier),

	("astro", Kind::Enum::Prettier),

	("vue", Kind::Enum::Prettier),

	("svelte", Kind::Enum::Prettier),

	("toml", Kind::Enum::Prettier),

	("yml", Kind::Enum::Prettier),

	("yaml", Kind::Enum::Prettier),

	("mdx", Kind::Enum::Prettier),

	("py", Kind::Enum::Python),

	("md", Kind::Enum::Prettier),

	("markdown", Kind::Enum::Prettier),
];

/// The pass that owns `At`, or none when no formatter claims it.
pub fn Fn(At:&Path) -> Option<Kind::Enum> {

	let Extension = {
		let Extension = At.extension()?;

		Extension.to_str()?.to_ascii_lowercase()
	};

	for (Name, Pass) in Owned {
		if Name == Extension {
			return Some(Pass);
		}
	}

	None
}
