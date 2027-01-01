//! # Format::Program::Python: format every Python file in one tree with `ruff`
//!
//! ## Contract
//!
//! - `Fn(&Path, &[PathBuf]) -> Type<()>`: format `Paths` in batches of
//!   `Batch::Const` with `ruff format`, then run `ruff check --fix .` in
//!   `LandRoot`.
//! - `MUST` send at most `Batch::Const` paths per `ruff format` call
//!   (mechanism: `Paths.chunks(Batch)`).
//! - `MUST NOT` abort on a non-zero exit code: stderr is printed and the
//!   remaining batches still run (mechanism: `match Done.Code` with an empty
//!   `0` arm and a printing `_` arm).
//! - Refuses a program that cannot start (mechanism: `Result` from
//!   `Command::Run::Fn` and `Pool::Blocking::Async::Fn`).
//!
//! ## Limits
//!
//! - Does not pass configuration flags or excludes; `pyproject.toml` owns both.
//! - Does not report how many files changed; only stderr from `ruff`.
//! - Does not format with a Rust implementation; `ruff` is the formatter.
//!
//! Because: `pyproject.toml` already states the shape and exclude list, so
//! this module names only the program and the files.
//!
//! Implementation detail: `Batch::Const` is the chunk size, used only by `Fn`.

mod Batch;

/// Format every Python file in one tree.
///
/// # Errors
///
/// Returns `Err` when `ruff` cannot be started or the pool fails; a non-zero
/// exit code is printed, not returned.
pub fn Fn(LandRoot: &Path, Paths: &[PathBuf]) -> ErrorResultType<()> {
	let Root = LandRoot.to_path_buf();

	Pool::Blocking::Async::Fn(
		{
			let Eliminated: Vec<Vec<PathBuf>> = Paths
				.chunks(crate::Program::Python::Batch::Const)
				.map(|Each| Each.to_vec())
				.collect();

			Eliminated
		},
		Arc::new(move |Each: &Vec<PathBuf>| -> ErrorResultType<()> {
			let mut Args: Vec<String> = vec!["format".to_string()];

			for At in Each.iter() {
				Args.push(At.display().to_string());
			}

			let Borrowed: Vec<&str> =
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
		}),
	)?;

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

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::{Command, Pool};
