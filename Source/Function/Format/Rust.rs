//=============================================================================//
// File Path: Element/Maintain/Source/Function/Format/Rust.rs
//=============================================================================//
// Module: Rust
//
// Brief Description: Format every Rust file in one tree with `rustfmt`.
//
// WHY THIS EXISTS:
// ================
//
// Rust has one formatter, it ships with the toolchain, and the tree's
// `rustfmt.toml` is written for it: tabs, eighty columns, a single blank
// line at most, and the paths under `ignore` that must never be rewritten.
// The pass therefore states the edition and hands over the files; every
// decision about shape is the configuration file's.
//
// The direct pass exists because `cargo fmt` only reaches a file through a
// `mod` declaration, so a module that is planned but not yet wired into a
// crate root is invisible to it. Handing `rustfmt` the file list catches
// exactly those orphans, which is why the list comes from the walk rather
// than from a crate graph.
//
// Placeholder: the formatting itself is `rustfmt`'s, not this crate's. A
// Rust rewrite of `rustfmt` is out of scope - it is the reference
// implementation of a language's style, it tracks the compiler's syntax,
// and it is the formatter every Rust developer already expects. The module
// retires when the tree stops using `rustfmt.toml`, not before.
//
// WHAT IT REFUSES:
// ================
//
// - A per-file call: `rustfmt` pays a startup cost per process, so the
//   paths arrive in batches and one call carries each batch.
// - A failure that aborts the run: a file whose `mod` declarations do not
//   resolve is reported and the next batch still runs, because the ported
//   script kept formatting after exactly that failure.
// - A configuration argument: `rustfmt` finds `rustfmt.toml` by walking up
//   from each file, so naming it here would be a second copy of the search.
//=============================================================================//

use std::path::{Path, PathBuf};

use crate::{
	Function::Command,
	Interface::Error::Result,
};

/// How many files one `rustfmt` call receives.
const Batch:usize = 25;

/// Format every Rust file in one tree.
pub fn Fn(LandRoot:&Path, Paths:&[PathBuf]) -> Result<()> {
	for Each in Paths.chunks(Batch) {
		let mut Args:Vec<String> = vec![
			"--edition".to_string(),
			"2024".to_string(),
		];

		for At in Each {
			Args.push(At.display().to_string());
		}

		let Borrowed:Vec<&str> =
			Args.iter().map(|Arg| Arg.as_str()).collect();

		let Done = Command::Run("rustfmt", &Borrowed, LandRoot)?;

		match Done.Code {
			0 => {}

			_ => {
				for Line in Done.Stderr.lines() {
					eprintln!("rustfmt\t{}", Line);
				}
			}
		}
	}

	Ok(())
}
