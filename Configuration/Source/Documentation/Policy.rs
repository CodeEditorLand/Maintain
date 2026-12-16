//! # Documentation::Policy: the `_headers` text in force
//!
//! ## What this is
//!
//! The Cloudflare Pages policy every rustdoc tree carries: the file beside this
//! module when it is readable, and the copy compiled into the binary when it is
//! not.
//!
//! ## Why it exists
//!
//! Two passes need the same text and must agree about it: `Header` writes it
//! into a tree, and `Verify` compares a tree against it. Resolving it once
//! means an edit to the file cannot make the writer and the checker disagree.
//!
//! The text is the `_headers` file beside this module, so the policy is edited
//! as the artefact it is and not as a Rust string literal. It is read at run
//! time, so an edit takes effect on the next render without a rebuild, and
//! compiled in, so a moved or deleted file cannot silently produce an empty
//! policy.
//!
//! ## What it refuses
//!
//! - An empty file: the policy is the reason the file exists, so a truncated
//!   one is a refusal rather than a silently empty header.
//! - An unreadable file: a permissions or encoding failure is reported, not
//!   answered with the compiled copy, so the two can never disagree in silence.
//! - A second spelling: `Source` is the only path.

use std::path::Path;

/// The policy file, relative to the Land root.
const Source:&str =
	"Element/Maintain/Configuration/Source/Documentation/_headers";

/// The policy compiled into the binary, used when the file is absent.
const Embedded:&str = include_str!("_headers");

/// The policy in force: the file on disk, or the copy compiled in.
pub fn Fn(LandRoot:&Path) -> Result<String, String> {
	let File = LandRoot.join(Source);

	match std::fs::read_to_string(&File) {
		Ok(Text) if Text.trim().is_empty() => Err(format!("{}: empty", Source)),

		Ok(Text) => Ok(Text),

		Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => {
			Ok(Embedded.to_string())
		},

		Err(Cause) => Err(format!("{}: {}", Source, Cause)),
	}
}
