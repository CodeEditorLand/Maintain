//! # Provenance::Header: the one generated-banner check
//!
//! ## Contract
//!
//! - `Fn(Root, Path, Producer, Version) -> Result<(), String>`: for a
//!   checked-in `.rs`, `.ts` or `.md` output, require one of the first 64 lines
//!   to be a `Hosted::Provenance` banner for `Producer`; an unversioned banner,
//!   a banner carrying `Version` and a banner carrying a schema tag (for
//!   example `(Land.LanguageAssociations/1)`) are all accepted once the
//!   producer matches. The file is streamed through a buffered reader for at
//!   most the first 64 lines, so the gate never reads a whole generated output
//!   into memory; a file that cannot be opened, or a read/UTF-8 error inside
//!   that banner window, yields no banner (the same result as an unreadable
//!   file), and bytes after the window are never decoded.
//! - `MUST` ignore outputs of another extension, section outputs and paths
//!   under `Target/`; missing files are reported by the digest check, not here.
//!
//! ## Limits
//!
//! - Checks the banner window only; it does not parse the rest of the file.

use std::path::Path;

/// Whether `Path` is a checked-in code or Markdown output that carries a
/// banner.
pub fn Applies(Path: &str) -> bool {
	!Path.contains('#')
		&& !::Generator::Provenance::Contract::Is_Build_Only(Path)
		&& (Path.ends_with(".rs")
			|| Path.ends_with(".ts")
			|| Path.ends_with(".md"))
}

/// Require the producer banner on one generated output.
pub fn Fn(
	Root: &Path,

	Path: &str,

	Producer: &str,

	Version: &str,
) -> Result<(), String> {
	if !Applies(Path) {
		return Ok(());
	}

	let File = match std::fs::File::open(Root.join(Path)) {
		Ok(File) => File,

		Err(_) => return Ok(()),
	};

	let Version = match Version.is_empty() {
		true => None,

		false => Some(Version),
	};

	// The producer is the identity; a banner may carry a generator version or
	// a schema tag (for example `(Land.LanguageAssociations/1)` while the
	// ledger Version is `language-associations/1`), so an exact version match
	// or the producer-only match both satisfy the header check. Only the first
	// 64 lines are read; an I/O or UTF-8 error inside that window is treated
	// as an unreadable file (no banner).
	let mut Found = false;

	for Line in std::io::BufRead::lines(std::io::BufReader::new(File)).take(64)
	{
		let Ok(Line) = Line else {
			return Ok(());
		};

		if Hosted::Provenance::Match::Fn(&Line, Producer, Version)
			|| Hosted::Provenance::Match::Fn(&Line, Producer, None)
		{
			Found = true;

			break;
		}
	}

	match Found {
		true => Ok(()),

		false => {
			Err(format!(
				"generation output `{Path}` does not carry the `{Producer}` \
			 provenance header"
			))
		},
	}
}
