//=============================================================================//
// File Path: Element/Maintain/Source/Function/Format/Dispatch.rs
//=============================================================================//
// Module: Dispatch
//
// Brief Description: Which pass owns one file, from its extension.
//
// WHY THIS EXISTS:
// ================
//
// A formatter is chosen by the file's extension and by nothing else, so the
// whole decision is one table. Keeping it in one table means a language
// cannot be claimed by two passes, a new extension is one row, and the walk
// never has to know what a formatter is - it asks this module and records
// the answer.
//
// The line-ending rule is not in the table, because it is not a choice: it
// applies to every file the walk yields, beside whichever formatter owns
// it. That is why one file is two targets and why the table has no
// `LineEnding` row to fall through to.
//
// WHAT IT REFUSES:
// ================
//
// - A content read: an extension is a name, so this module never opens the
//   file; whether a file is text is decided where it is read, and that is
//   why a pass can report a skip.
// - A second table: the shell script, the Prettier glob and this table name
//   the same set, and this is the one the Rust pass reads.
// - A fallback: a file with no extension or an unclaimed one is not handed
//   to a formatter that would guess.
//=============================================================================//

use std::path::Path;

use crate::Interface::Format::Kind::Kind;

/// Every extension a formatter owns, and the pass that owns it.
///
/// The Prettier rows are the set its configuration and ignore file already
/// cover: the markup and template extensions, the styles, the JSON family,
/// TOML and YAML. `md` and `markdown` are the two Markdown extensions, and
/// they belong to the native table pass rather than to Prettier, which is
/// why no `.md` row appears under it.
const Owned:[(&str, Kind); 27] = [
	("sh", Kind::Shell),
	("bash", Kind::Shell),
	("zsh", Kind::Shell),
	("rs", Kind::Rust),
	("ts", Kind::TypeScript),
	("tsx", Kind::TypeScript),
	("mts", Kind::TypeScript),
	("cts", Kind::TypeScript),
	("js", Kind::TypeScript),
	("jsx", Kind::TypeScript),
	("mjs", Kind::TypeScript),
	("cjs", Kind::TypeScript),
	("json", Kind::TypeScript),
	("jsonc", Kind::TypeScript),
	("css", Kind::TypeScript),
	("scss", Kind::TypeScript),
	("html", Kind::TypeScript),
	("astro", Kind::TypeScript),
	("vue", Kind::TypeScript),
	("svelte", Kind::TypeScript),
	("toml", Kind::TypeScript),
	("yml", Kind::TypeScript),
	("yaml", Kind::TypeScript),
	("mdx", Kind::TypeScript),
	("py", Kind::Python),
	("md", Kind::Markdown),
	("markdown", Kind::Markdown),
];

/// The pass that owns `At`, or none when no formatter claims it.
pub fn Fn(At:&Path) -> Option<Kind> {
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
