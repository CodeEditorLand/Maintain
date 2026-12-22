//! # Format::TypeScript: format every file Prettier owns with `prettier`
//!
//! ## Contract
//!
//! - `Fn(&Path, &[PathBuf]) -> Type<()>`: run `prettier --write --ignore-path
//!   .prettierignore` in batches of `Batch` over `Paths` in `LandRoot`.
//! - `MUST` pass `--ignore-path .prettierignore` on every call (mechanism:
//!   fixed leading arguments in `Args`).
//! - `MUST` send at most `Batch` paths per `prettier` call (mechanism:
//!   `Paths.chunks(Batch)`).
//! - `MUST NOT` abort on a non-zero exit code: stderr is printed and the next
//!   batch still runs (mechanism: `match Done.Code` with an empty `0` arm and a
//!   printing `_` arm).
//! - Refuses a program that cannot start (mechanism: `Result` from
//!   `Command::Run::Fn` and `Pool::Async`).
//!
//! ## Limits
//!
//! - Does not fall back to `node_modules/prettier/bin/prettier.cjs`; it runs
//!   `prettier` from the search path.
//! - Does not list the extensions it owns; `Dispatch` owns the extension table.
//! - Does not format with a Rust implementation; `prettier` is the formatter.
//!
//! Because: one program owns the configured extension set, so splitting by
//! language would restate the same configuration file in several modules.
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
///
/// # Errors
///
/// Returns `Err` when `prettier` cannot be started or the pool fails; a
/// non-zero exit code is printed, not returned.
pub fn Fn(LandRoot:&Path, Paths:&[PathBuf]) -> Type<()> {

	let Root = LandRoot.to_path_buf();

	Pool::Async(
		{
			let Eliminated:Vec<Vec<PathBuf>> =
				Paths.chunks(Batch).map(|Each| Each.to_vec()).collect();

			Eliminated
		},

		Arc::new(move |Each:&Vec<PathBuf>| -> Type<()> {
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
		}),
	)?;

	Ok(())
}
