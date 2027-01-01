//! # DocumentationCore::Header: the one hand-maintained file in a rustdoc tree
//!
//! ## What this is
//!
//! Writes `doc/_headers` into one tree from the policy in force, and writes
//! nothing when the bytes already match.
//!
//! ## Why it exists
//!
//! The file is the Cloudflare Pages policy that lets `editor.land` frame the
//! rustdoc output, and rustdoc does not produce it. A render that replaces a
//! tree built by an older rustdoc deletes the output directory outright, so the
//! policy disappears with it and the site silently stops embedding. Writing it
//! back is part of rendering, not a step a person remembers.
//!
//! ## What it refuses
//!
//! - A timestamp or a digest: the bytes are a file, so a second run with the
//!   same policy produces no diff.
//! - A missing directory: `fs::write` fails and the caller reports it, rather
//!   than the file being created somewhere else.
//! - A second location: the path is the tree's own `doc/`, never the crate
//!   root.

/// Write `doc/_headers` into one tree when its bytes differ.
pub fn Fn(LandRoot: &Path, Directory: &Path) -> ErrorResultType<()> {

	let Wanted = match Policy::Fn(LandRoot) {
		Ok(Wanted) => Wanted,

		Err(Cause) => return Err(RuntimeErrorEnum::Refused(Cause)),
	};

	let File = Directory.join(Tree::Path).join("doc").join("_headers");

	match File.parent().map(|Each| Each.is_dir()).unwrap_or(false) {
		true => {},

		false => {
			return Err(RuntimeErrorEnum::IO(std::io::Error::new(
				std::io::ErrorKind::NotFound,

				format!("missing directory for {}", File.display()),
			)));
		},
	}

	Hosted::File::WriteChanged::Fn(&File, &Wanted)
		.map_err(|Why| RuntimeErrorEnum::IO(std::io::Error::other(Why)))?;

	let _ = Hosted::Scan::Cache::Note_Write(LandRoot, &[File]);

	Ok(())
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::{Policy, Tree};
