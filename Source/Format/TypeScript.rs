//! # Format::TypeScript: format every file Prettier owns with `prettier`
//!
//! ## What this is
//!
//! The batch call to `prettier --write`, and the exit code it returned.
//!
//! ## Why it exists
//!
//! One program owns sixteen extensions here, and it owns them because they
//! share a configuration: eighty columns, tabs, double quotes, trailing
//! commas, and a plugin list that knows about Astro, Svelte, TOML, SQL and
//! package metadata. Splitting that set by language would mean five modules
//! that each restate the same configuration file, so the pass is one module
//! for one program and the extension table is the only place the set is
//! written down.
//!
//! The ignore file is named explicitly. Prettier can resolve an ignore file
//! of its own, but the tree's exclusion set is `.prettierignore` and the
//! editor pins the same file, so the command line names it rather than
//! trusting a default that a future version may change.
//!
//! Placeholder: the formatting itself is `prettier`'s, not this crate's.
//! The module retires the day the tree wants a formatter written in Rust
//! for this set; that is a parser per language plus the plugin surface the
//! configuration depends on, not a missing API, and it is out of scope
//! here.
//!
//! ## What it refuses
//!
//! - A per-file call: a spawn per file over this tree is minutes instead of
//!   seconds, so the paths arrive in batches and one call carries each batch.
//! - A failure that aborts the run: a file with a plugin error is reported and
//!   the next batch still runs, because the ported script kept going for
//!   exactly that reason - Rust and Python still had to be formatted.
//! - A resolution ladder: the ported script fell back to
//!   `node_modules/prettier/bin/prettier.cjs` when the `.bin` shim was not
//!   executable. This pass runs `prettier` from the search path, so a tree
//!   whose shim is broken is one install away from being formatted.
//!
//! Implementation detail: `Batch` is the chunk size, used only by `Fn`.

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use crate::Runtime::{Command, Error::Result::Type, Pool};

/// How many files one `prettier` call receives.
const Batch:usize = 100;

/// Format every file Prettier owns in one tree.
pub fn Fn(LandRoot:&Path, Paths:&[PathBuf]) -> Type<()> {
	let Batches:Vec<Vec<PathBuf>> =
		Paths.chunks(Batch).map(|Each| Each.to_vec()).collect();

	let Root = LandRoot.to_path_buf();

	let Work = Arc::new(move |Each:&Vec<PathBuf>| -> Type<()> {
		let mut Args:Vec<String> = vec![
			"--write".to_string(),
			"--ignore-path".to_string(),
			".prettierignore".to_string(),
		];

		for At in Each.iter() {
			Args.push(At.display().to_string());
		}

		let Borrowed:Vec<&str> =
			Args.iter().map(|Argument| Argument.as_str()).collect();

		let Done = Command::Run::Fn("prettier", &Borrowed, &Root)?;

		match Done.Code {
			0 => {},

			_ => {
				for Line in Done.Stderr.lines() {
					eprintln!("prettier	{}", Line);
				}
			},
		}

		Ok(())
	});

	Pool::Async(Batches, Work)?;

	Ok(())
}
