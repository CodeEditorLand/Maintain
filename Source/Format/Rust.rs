//! # Format::Rust: format every Rust file in one tree with `rustfmt`
//!
//! ## What this is
//!
//! The batch call to `rustfmt`, the edition argument, and the exit code it
//! returned.
//!
//! ## Why it exists
//!
//! Rust has one formatter, it ships with the toolchain, and the tree's
//! `rustfmt.toml` is written for it: tabs, eighty columns, a single blank
//! line at most, and the paths under `ignore` that must never be rewritten.
//! The pass therefore states the edition and hands over the files; every
//! decision about shape is the configuration file's.
//!
//! The direct pass exists because `cargo fmt` only reaches a file through a
//! `mod` declaration, so a module that is planned but not yet wired into a
//! crate root is invisible to it. Handing `rustfmt` the file list catches
//! exactly those orphans, which is why the list comes from the walk rather
//! than from a crate graph.
//!
//! Two calls, not one. `cargo fmt --all` formats each crate through its own
//! root, which is the module-aware pass and the one that reads the crate
//! graph; the direct `rustfmt` batch follows and reaches every file the
//! graph does not declare. Either pass alone leaves a class of file
//! unformatted, so the module runs both in the ported order.
//!
//! The direct batch passes `skip_children=true`, and that is not an
//! optimisation of the output - the output is identical either way. Without
//! it, `rustfmt` on a crate root formats every module below it, so a batch
//! that contains `Library.rs` formats the whole crate, and the next batch
//! formats it again through the next root. The pass would do the tree N
//! times over and, with several workers, format the same file from several
//! processes at once. With the flag each file is exactly one unit of work,
//! which is what the batch size and the pool assume.
//!
//! Placeholder: the formatting itself is `rustfmt`'s, not this crate's. A
//! Rust rewrite of `rustfmt` is out of scope - it is the reference
//! implementation of a language's style, it tracks the compiler's syntax,
//! and it is the formatter every Rust developer already expects. The module
//! retires when the tree stops using `rustfmt.toml`, not before.
//!
//! ## What it refuses
//!
//! - A per-file call: `rustfmt` pays a startup cost per process, so the paths
//!   arrive in batches and one call carries each batch.
//! - A failure that aborts the run: a file whose `mod` declarations do not
//!   resolve is reported and the next batch still runs, because the ported
//!   script kept formatting after exactly that failure.
//! - A configuration path: `rustfmt` finds `rustfmt.toml` by walking up from
//!   each file, so naming the file here would be a second copy of the search.
//!   The one `--config` key this pass sets is `skip_children`, which is a
//!   unit-of-work choice rather than a second search.
//!
//! Implementation detail: `Batch` is the chunk size, used only by `Fn`.

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use crate::Runtime::{Command, Error::Result::Type, Pool};

/// How many files one `rustfmt` call receives.
///
/// `rustfmt` is one process per call, and its startup is most of the cost on
/// a tree this size: 2 580 files at 25 per call is 104 spawns. A larger
/// batch is the same output - rustfmt formats each file independently - and
/// a fifth of the processes.
const Batch:usize = 200;

/// Format every Rust file in one tree.
pub fn Fn(LandRoot:&Path, Paths:&[PathBuf]) -> Type<()> {
	if Paths.is_empty() {
		return Ok(());
	}

	let Done = Command::Run::Fn("cargo", &["fmt", "--all"], LandRoot)?;

	match Done.Code {
		0 => {},

		_ => {
			for Line in Done.Stderr.lines() {
				eprintln!("cargo fmt	{}", Line);
			}
		},
	}

	let Batches:Vec<Vec<PathBuf>> =
		Paths.chunks(Batch).map(|Each| Each.to_vec()).collect();

	let Root = LandRoot.to_path_buf();

	let Work = Arc::new(move |Each:&Vec<PathBuf>| -> Type<()> {
		let mut Args:Vec<String> = vec![
			"--edition".to_string(),
			"2024".to_string(),
			"--config".to_string(),
			"skip_children=true".to_string(),
		];

		for At in Each.iter() {
			Args.push(At.display().to_string());
		}

		let Borrowed:Vec<&str> =
			Args.iter().map(|Argument| Argument.as_str()).collect();

		let Done = Command::Run::Fn("rustfmt", &Borrowed, &Root)?;

		match Done.Code {
			0 => {},

			_ => {
				for Line in Done.Stderr.lines() {
					eprintln!("rustfmt	{}", Line);
				}
			},
		}

		Ok(())
	});

	Pool::Async(Batches, Work)?;

	Ok(())
}
