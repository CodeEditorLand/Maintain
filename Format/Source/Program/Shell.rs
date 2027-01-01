//! # Format::Program::Shell: format every shell script in one tree with `shfmt`
//!
//! ## Contract
//!
//! - `Fn(&Path, &[PathBuf]) -> Type<()>`: run `shfmt -w` in batches of
//!   `Batch::Const` over `Paths` in `LandRoot`.
//! - `MUST` pass each path as its own argument (mechanism: `Vec<String>` args
//!   handed to `Command::Run::Fn`).
//! - `MUST` send at most `Batch::Const` paths per `shfmt` call (mechanism:
//!   `Paths.chunks(Batch)`).
//! - `MUST NOT` abort on a non-zero exit code: stderr is printed and the next
//!   batch still runs (mechanism: `match Done.Code` with an empty `0` arm and a
//!   printing `_` arm).
//! - Refuses a program that cannot start (mechanism: `Result` from
//!   `Command::Run::Fn` and `Pool::Blocking::Async::Fn`).
//!
//! ## Limits
//!
//! - Does not pass indentation options; `shfmt` reads `.editorconfig`.
//! - Does not format with a Rust implementation; `shfmt` is the formatter.
//!
//! Because: a shell script has no compiler and no standard shape, so its
//! formatting is a tool's opinion and the tree already runs `shfmt`.
//!
//! Implementation detail: `Batch::Const` is the chunk size, used only by `Fn`.

mod Batch;

/// Format every shell script in one tree.
///
/// # Errors
///
/// Returns `Err` when `shfmt` cannot be started or the pool fails; a non-zero
/// exit code is printed, not returned.
pub fn Fn(LandRoot: &Path, Paths: &[PathBuf]) -> ErrorResultType<()> {
	let Root = LandRoot.to_path_buf();

	Pool::Blocking::Async::Fn(
		{
			let Eliminated: Vec<Vec<PathBuf>> = Paths
				.chunks(crate::Program::Shell::Batch::Const)
				.map(|Each| Each.to_vec())
				.collect();

			Eliminated
		},
		Arc::new(move |Each: &Vec<PathBuf>| -> ErrorResultType<()> {
			let mut Args: Vec<String> = vec!["-w".to_string()];

			for At in Each.iter() {
				Args.push(At.display().to_string());
			}

			let Borrowed: Vec<&str> =
				Args.iter().map(|Argument| Argument.as_str()).collect();

			let Done = Command::Run::Fn("shfmt", &Borrowed, &Root)?;

			match Done.Code {
				0 => {},

				_ => {
					for Line in Done.Stderr.lines() {
						eprintln!("shfmt	{}", Line);
					}
				},
			}

			Ok(())
		}),
	)?;

	Ok(())
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::{Command, Pool};
