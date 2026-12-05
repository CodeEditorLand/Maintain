
//! # Format::Dispatch: which pass owns one file, from its extension
//!
//! ## What this is
//!
//! The one table that maps a file extension to the pass that owns it.
//!
//! ## Why it exists
//!
//! A formatter is chosen by the file's extension and by nothing else, so
//! the whole decision is one table. Keeping it in one table means a
//! language cannot be claimed by two passes, a new extension is one row,
//! and the walk never has to know what a formatter is - it asks this
//! module and records the answer.
//!
//! The line-ending rule is not in the table, because it is not a choice:
//! it applies to every file the walk yields, beside whichever formatter
//! owns it. That is why one file is two targets and why the table has no
//! line-ending row to fall through to.
//!
//! ## What it refuses
//!
//! - A content read: an extension is a name, so this module never opens
//!   the file; whether a file is text is decided where it is read, and
//!   that is why a pass can report a skip.
//! - A second table: the shell script, the Prettier glob and this table
//!   name the same set, and this is the one the Rust pass reads.
//! - A fallback: a file with no extension or an unclaimed one is not
//!   handed to a formatter that would guess.
//!
//! Implementation detail: `Owned` is the table, used only by `Fn`.

use std::path::Path;

use crate::Format::Kind;

/// Every extension a formatter owns, and the pass that owns it.
///
/// The Prettier rows are the set its configuration and ignore file already
/// cover: the markup and template extensions, the styles, the JSON family,
/// TOML and YAML. `md` and `markdown` are the two Markdown extensions, and
/// they belong to the native table pass rather than to Prettier, which is
/// why no `.md` row appears under it.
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
	("md", Kind::Enum::Markdown),
	("markdown", Kind::Enum::Markdown),
];

/// The pass that owns `At`, or none when no formatter claims it.
pub fn Fn(At:&Path) -> Option<Kind::Enum> {
	let Extension = match At.extension() {
		Some(Extension) => Extension.to_str()?.to_ascii_lowercase(),
		None => return None,
	};

	for (Name, Pass) in Owned {
		if Name == Extension {
			return Some(Pass);
		}
	}

	None
}
