//=============================================================================//
// File Path: Element/Maintain/Source/Function/Format/TypeScript.rs
//=============================================================================//
// Module: TypeScript
//
// Brief Description: Format every file Prettier owns with `prettier`.
//
// WHY THIS EXISTS:
// ================
//
// One program owns sixteen extensions here, and it owns them because they
// share a configuration: eighty columns, tabs, double quotes, trailing
// commas, and a plugin list that knows about Astro, Svelte, TOML, SQL and
// package metadata. Splitting that set by language would mean five modules
// that each restate the same configuration file, so the pass is one module
// for one program and the extension table is the only place the set is
// written down.
//
// Placeholder: the formatting itself is `prettier`'s, not this crate's. The
// module retires the day the tree wants a formatter written in Rust for
// this set; that is a parser per language plus the plugin surface the
// configuration depends on, not a missing API, and it is out of scope here.
//
// WHAT IT REFUSES:
// ================
//
// - A per-file call: a spawn per file over this tree is minutes instead of
//   seconds, so the paths arrive in batches and one call carries each batch.
// - A failure that aborts the run: a file with a plugin error is reported
//   and the next batch still runs, because the ported script kept going for
//   exactly that reason - Rust and Python still had to be formatted.
// - A resolution ladder: the ported script fell back to
//   `node_modules/prettier/bin/prettier.cjs` when the `.bin` shim was not
//   executable. This pass runs `prettier` from the search path, so a tree
//   whose shim is broken is one install away from being formatted.
//=============================================================================//

use std::path::{Path, PathBuf};

use crate::{
	Function::Command,
	Interface::Error::Result,
};

/// How many files one `prettier` call receives.
const Batch:usize = 100;

/// Format every file Prettier owns in one tree.
pub fn Fn(LandRoot:&Path, Paths:&[PathBuf]) -> Result<()> {
	for Each in Paths.chunks(Batch) {
		let mut Args:Vec<String> = vec!["--write".to_string()];

		for At in Each {
			Args.push(At.display().to_string());
		}

		let Borrowed:Vec<&str> =
			Args.iter().map(|Arg| Arg.as_str()).collect();

		let Done = Command::Run("prettier", &Borrowed, LandRoot)?;

		match Done.Code {
			0 => {}

			_ => {
				for Line in Done.Stderr.lines() {
					eprintln!("prettier\t{}", Line);
				}
			}
		}
	}

	Ok(())
}
