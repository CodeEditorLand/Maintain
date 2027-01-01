//! # Format::Program::TypeScript: format every file Prettier owns with `prettier`
//!
//! ## Contract
//!
//! - `Fn(&Path, &[PathBuf]) -> Type<()>`: run `prettier --write --ignore-path
//!   .prettierignore` over `Paths` in `LandRoot`, grouped into calls whose
//!   combined path characters stay under `Budget::Const`.
//! - `MUST` pass `--ignore-path .prettierignore` on every call (mechanism:
//!   fixed leading arguments in `Args`).
//! - `MUST` keep each call's command line under `Budget::Const` characters
//!   (mechanism: `Chunk::Fn` packs paths until the next would exceed
//!   `Budget::Const`). On Windows `prettier` resolves to a `.CMD` shim, so the
//!   line goes through `cmd.exe`, whose limit is 8,191 characters - far below
//!   the 32,767 of `CreateProcess` that a fixed file count would assume.
//! - `MUST NOT` abort on a non-zero exit code: stderr is printed and the next
//!   batch still runs (mechanism: `match Done.Code` with an empty `0` arm and a
//!   printing `_` arm).
//! - Refuses a program that cannot start (mechanism: `Result` from
//!   `Command::Run::Fn` and `Pool::Blocking::Async::Fn`).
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
//! Implementation detail: `Budget::Const` is the per-call path-character
//! budget, used only by `Chunk::Fn`.

mod Budget;

mod Chunk;

/// Format every file Prettier owns in one tree.
///
/// # Errors
///
/// Returns `Err` when `prettier` cannot be started or the pool fails; a
/// non-zero exit code is printed, not returned.
pub fn Fn(LandRoot: &Path, Paths: &[PathBuf]) -> ErrorResultType<()> {
	let Root = LandRoot.to_path_buf();

	Pool::Blocking::Async::Fn(
		{
			let Eliminated: Vec<Vec<PathBuf>> =
				crate::Program::TypeScript::Chunk::Fn(Paths);

			Eliminated
		},
		Arc::new(move |Each: &Vec<PathBuf>| -> ErrorResultType<()> {
			let mut Args: Vec<String> = vec![
				"--write".to_string(),
				"--ignore-path".to_string(),
				".prettierignore".to_string(),
			];

			for At in Each.iter() {
				Args.push(At.display().to_string());
			}

			let Borrowed: Vec<&str> =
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

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::{Command, Pool};
