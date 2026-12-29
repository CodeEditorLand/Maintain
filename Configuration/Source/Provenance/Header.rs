//! # Provenance::Header: the one generated-banner check
//!
//! ## Contract
//!
//! - `Fn(Root, Path, Producer, Version) -> Result<(), String>`: for a
//!   checked-in `.rs`, `.ts` or `.md` output, require one of the first 64 lines
//!   to be a `Hosted::Provenance` banner for `Producer`; an unversioned banner,
//!   a banner carrying `Version` and a banner carrying a schema tag (for
//!   example `(Land.ContributionGraph/1)`) are all accepted once the producer
//!   matches.
//! - `MUST` ignore outputs of another extension, section outputs and paths
//!   under `Target/`; missing files are reported by the digest check, not here.
//!
//! ## Limits
//!
//! - Checks the banner window only; it does not parse the rest of the file.

use std::path::Path;

/// Whether `Path` is a checked-in code or Markdown output that carries a
/// banner.
pub fn Applies(Path:&str) -> bool {
	!Path.contains('#')
		&& !::Generator::Provenance::Contract::Is_Build_Only(Path)
		&& (Path.ends_with(".rs")
			|| Path.ends_with(".ts")
			|| Path.ends_with(".md"))
}

/// Require the producer banner on one generated output.
pub fn Fn(
	Root:&Path,

	Path:&str,

	Producer:&str,

	Version:&str,
) -> Result<(), String> {
	if !Applies(Path) {
		return Ok(());
	}

	let Text = match std::fs::read_to_string(Root.join(Path)) {
		Ok(Text) => Text,

		Err(_) => return Ok(()),
	};

	let Version = match Version.is_empty() {
		true => None,

		false => Some(Version),
	};

	// The producer is the identity; a banner may carry a generator version or
	// a schema tag (for example `(Land.ContributionGraph/1)` while the ledger
	// Version is `contribution-graph/1`), so an exact version match or the
	// producer-only match both satisfy the header check.
	let Found = Text.lines().take(64).any(|Line| {
		Hosted::Provenance::Match::Fn(Line, Producer, Version)
			|| Hosted::Provenance::Match::Fn(Line, Producer, None)
	});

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
