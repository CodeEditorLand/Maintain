//! # Format::TypeScript: format every file Prettier owns with `prettier`
//!
//! ## Contract
//!
//! - `Fn(&Path, &[PathBuf]) -> Type<()>`: run `prettier --write --ignore-path
//!   .prettierignore` over `Paths` in `LandRoot`, grouped into calls whose
//!   combined path characters stay under `Budget`.
//! - `MUST` pass `--ignore-path .prettierignore` on every call (mechanism:
//!   fixed leading arguments in `Args`).
//! - `MUST` keep each call's command line under `Budget` characters (mechanism:
//!   `Chunk` packs paths until the next would exceed `Budget`). On Windows
//!   `prettier` resolves to a `.CMD` shim, so the line goes through `cmd.exe`,
//!   whose limit is 8,191 characters - far below the 32,767 of `CreateProcess`
//!   that a fixed file count would assume.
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
//! Implementation detail: `Budget` is the per-call path-character budget, used
//! only by `Chunk`.

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use crate::Runtime::{Command, Error::Result::Type, Pool};

/// Maximum combined characters of file paths one `prettier` call receives.
///
/// Leaves headroom under the 8,191-character `cmd.exe` limit for the program
/// path, flags and quoting.
const Budget:usize = 7000;

/// Split `Paths` into calls whose quoted path arguments fit `Budget`.
fn Chunk(Paths:&[PathBuf]) -> Vec<Vec<PathBuf>> {
	let mut Calls:Vec<Vec<PathBuf>> = Vec::new();

	let mut Current:Vec<PathBuf> = Vec::new();

	let mut Used:usize = 0;

	for At in Paths.iter() {
		// Quoted argument plus the separating space.
		let Cost = At.display().to_string().len() + 3;

		if !Current.is_empty() && Used + Cost > Budget {
			Calls.push(std::mem::take(&mut Current));

			Used = 0;
		}

		Used += Cost;

		Current.push(At.clone());
	}

	if !Current.is_empty() {
		Calls.push(Current);
	}

	Calls
}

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
			let Eliminated:Vec<Vec<PathBuf>> = Chunk(Paths);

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
