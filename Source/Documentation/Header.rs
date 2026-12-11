//! # Documentation::Header: the one hand-maintained file in a rustdoc tree
//!
//! ## What this is
//!
//! Writes `doc/_headers` into one tree, from the policy file when it is
//! readable and from the copy compiled into the binary when it is not, and
//! writes nothing when the bytes are already what they should be.
//!
//! ## Why it exists
//!
//! The file is the Cloudflare Pages policy that lets `editor.land` frame the
//! rustdoc output, and rustdoc does not produce it. A render that replaces a
//! tree built by an older rustdoc deletes the output directory outright, so the
//! policy disappears with it and the site silently stops embedding. Writing it
//! back is part of rendering, not a step a person remembers.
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
//! - A timestamp or a digest: the bytes are a file, so a second run with the
//!   same file produces no diff.
//! - A missing directory: `fs::write` fails and the caller reports it, rather
//!   than the file being created somewhere else.
//! - A second location: the path is the tree's own `doc/`, never the crate
//!   root.
//!
//! Implementation detail: `Content` is used by `Fn` alone.

use std::path::Path;

use crate::{
	Documentation::Tree,
	Runtime::Error::{Enum, Result::Type},
};

/// The policy file, relative to the Land root.
const Source:&str = "Element/Maintain/Source/Documentation/_headers";

/// The policy compiled into the binary, used when the file is absent.
const Embedded:&str = include_str!("_headers");

/// Write `doc/_headers` into one tree when its bytes differ.
pub fn Fn(LandRoot:&Path, Directory:&Path) -> Type<()> {
	let Wanted = match Content(LandRoot) {
		Ok(Wanted) => Wanted,

		Err(Cause) => return Err(Enum::Refused(Cause)),
	};

	let File = Directory.join(Tree::Path).join("doc").join("_headers");

	match std::fs::read_to_string(&File) {
		Ok(Existing) if Existing == Wanted => Ok(()),

		_ => {
			std::fs::write(&File, &Wanted)?;

			Ok(())
		},
	}
}

/// The policy in force: the file on disk, or the copy compiled in.
fn Content(LandRoot:&Path) -> Result<String, String> {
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
