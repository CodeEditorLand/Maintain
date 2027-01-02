//! # Gate::Complete_Inputs: complete semantic input digest for broad-read Gate checks
//!
//! ## Contract
//!
//! - `Digest(Root, Entries) -> String`: one SHA-256 over an ordered complete
//!   input declaration list for a broad-read Gate check, using the shared
//!   `Hosted::Scan` stamp-validated caches (`Hosted::Scan::Cache::Bind(Root)`,
//!   `Hosted::Scan::Tree::{File, Directory, Glob}`) for files, directories and
//!   globs, and `Generator::Provenance::Digest::Declared::Input_With::Fn` for
//!   `Target/Knowledge.redb#<Section>` selectors. Missing paths contribute an
//!   explicit `Missing` row so creating or removing one changes the digest.
//! - `MUST` produce the same digest for the same file contents regardless of
//!   file modification times, sizes on disk or host paths; the stamp cache is
//!   only a fast path to the content digest.
//! - `MUST NOT` read or write a second cache: the persistent parsed-metadata
//!   cache belongs to `Hosted::Scan::Cache` and the outcome marker belongs to
//!   `Validate::Incremental`/`Hosted::Stage::Cache`.
//!
//! ## Limits
//!
//! - The caller owns the entry list; this helper only classifies and digests.
//! - A glob that matches nothing contributes its empty digest row; a directory
//!   is digested through `Hosted::Scan::Tree::Directory` with the shared
//!   directory-manifest reuse.

/// Complete semantic input digest of a broad-read Gate check.
pub fn Digest(Root: &std::path::Path, Entries: &[&str]) -> String {
	Hosted::Scan::Cache::Bind(Root);

	let mut Parts: Vec<String> =
		vec![String::from("land.gate-complete-inputs/1")];

	for Entry in Entries {
		let Row = if Entry.starts_with("Target/Knowledge.redb#") {
			let Input =
				::Generator::Provenance::Digest::Declared::Input_With::Fn(Root, Entry, None);

			format!(
				"{Entry}\t{}\t{}\t{}",
				Input.Kind, Input.SHA256, Input.Bytes
			)
		} else if Entry.contains('*') || Entry.contains('?') {
			match Hosted::Scan::Tree::Glob(Root, Entry) {
				Ok((Digest, Bytes)) => {
					format!("{Entry}\tGlob\t{Digest}\t{Bytes}")
				},

				Err(_) => format!("{Entry}\tMissing\t\t0"),
			}
		} else {
			let At = Root.join(Entry);

			if At.is_file() {
				match Hosted::Scan::Tree::File(&At) {
					Ok((Digest, Bytes)) => {
						format!("{Entry}\tFile\t{Digest}\t{Bytes}")
					},

					Err(_) => format!("{Entry}\tMissing\t\t0"),
				}
			} else if At.is_dir() {
				match Hosted::Scan::Tree::Directory(&At) {
					Ok((Digest, Bytes)) => {
						format!("{Entry}\tDirectory\t{Digest}\t{Bytes}")
					},

					Err(_) => format!("{Entry}\tMissing\t\t0"),
				}
			} else {
				format!("{Entry}\tMissing\t\t0")
			}
		};

		Parts.push(Row);
	}

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}
