//! # Format::Python: format every Python file in one tree with `ruff`
//!
//! ## What this is
//!
//! The batch call to `ruff format`, the tree-wide `ruff check --fix`, and
//! the exit codes both returned.
//!
//! ## Why it exists
//!
//! `pyproject.toml` already states the shape this tree wants for Python -
//! eighty columns, tabs, and the extended exclude list that keeps generated
//! and vendored trees out - and `ruff format` is the program that reads it.
//! The pass therefore names the program and the files; the configuration
//! stays where the Python tooling expects to find it.
//!
//! Placeholder: the formatting itself is `ruff`'s, not this crate's. The
//! module retires the day the tree wants a Python formatter written in
//! Rust; that is a parser for an indentation-sensitive grammar, not a
//! missing API, and it is out of scope here.
//!
//! ## What it refuses
//!
//! - A per-file call: a spawn per file over this tree is minutes instead of
//!   seconds, so the paths arrive in batches and one call carries each batch.
//! - A failure that aborts the run: a file `ruff` cannot parse is reported and
//!   the next batch still runs, because the ported script tolerated it.
//! - A second exclude list: `pyproject.toml` names the trees to skip, so this
//!   module does not repeat them and cannot disagree with the configuration.
//!
//! Implementation detail: `Batch` is the chunk size, used only by `Fn`.

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use crate::Runtime::{Command, Error::Result::Type, Pool};

/// How many files one `ruff` call receives.
const Batch:usize = 100;

/// Format every Python file in one tree.
pub fn Fn(LandRoot:&Path, Paths:&[PathBuf]) -> Type<()> {
	let Batches:Vec<Vec<PathBuf>> =
		Paths.chunks(Batch).map(|Each| Each.to_vec()).collect();

	let Root = LandRoot.to_path_buf();

	let Work = Arc::new(move |Each:&Vec<PathBuf>| -> Type<()> {
		let mut Args:Vec<String> = vec!["format".to_string()];

		for At in Each.iter() {
			Args.push(At.display().to_string());
		}

		let Borrowed:Vec<&str> =
			Args.iter().map(|Argument| Argument.as_str()).collect();

		let Done = Command::Run::Fn("ruff", &Borrowed, &Root)?;

		match Done.Code {
			0 => {},

			_ => {
				for Line in Done.Stderr.lines() {
					eprintln!("ruff	{}", Line);
				}
			},
		}

		Ok(())
	});

	Pool::Async(Batches, Work)?;

	let Done = Command::Run::Fn("ruff", &["check", "--fix", "."], LandRoot)?;

	match Done.Code {
		0 => {},

		_ => {
			for Line in Done.Stderr.lines() {
				eprintln!("ruff	{}", Line);
			}
		},
	}

	Ok(())
}
