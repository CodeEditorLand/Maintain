//! # Format::Program::Rust: format every Rust file in one tree with `rustfmt`
//!
//! ## Contract
//!
//! - `Fn(&Path, &[PathBuf]) -> Type<()>`: return early when `Paths` is empty,
//!   run `cargo fmt --all` in `LandRoot`, then run `rustfmt` over `Paths` in
//!   calls whose combined path characters stay under `Budget::Const`.
//! - `MUST` pass `--edition 2024` and `--config skip_children=true` to every
//!   `rustfmt` call (mechanism: fixed leading arguments in `Args`).
//! - `MUST` keep each call's command line under `Budget::Const` characters
//!   (mechanism: `Chunk::Fn` packs paths until the next would exceed
//!   `Budget::Const`). `rustfmt` resolves to a native `.exe` spawned directly,
//!   so the limit is `CreateProcess`'s 32,767 characters, not `cmd.exe`'s
//!   8,191; a fixed file count overflows once paths are long.
//! - `MUST NOT` abort on a non-zero exit code: stderr is printed and the next
//!   batch still runs (mechanism: `match Done.Code` with an empty `0` arm and a
//!   printing `_` arm).
//! - Refuses a program that cannot start (mechanism: `Result` from
//!   `Command::Run::Fn` and `Pool::Blocking::Async::Fn`).
//!
//! ## Limits
//!
//! - Does not name a configuration path; `rustfmt` walks up to find
//!   `rustfmt.toml`.
//! - Does not run `cargo fmt` when `Paths` is empty.
//! - Does not format with a Rust implementation; `rustfmt` is the reference
//!   implementation and tracks the compiler syntax.
//!
//! Because: `cargo fmt --all` reaches only modules declared in a crate root,
//! while the direct `rustfmt` batch reaches orphan files the walk found.
//!
//! Implementation detail: `Budget::Const` is the per-call path-character
//! budget, used only by `Chunk::Fn`.

pub mod Budget;

pub mod Chunk;

/// Format every Rust file in one tree.
///
/// # Errors
///
/// Returns `Err` when `cargo fmt` or `rustfmt` cannot be started or the pool
/// fails; non-zero exit codes are printed, not returned.
pub fn Fn(LandRoot: &Path, Paths: &[PathBuf]) -> ErrorResultType<()> {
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

	let Root = LandRoot.to_path_buf();

	Pool::Blocking::Async::Fn(
		{
			let Eliminated: Vec<Vec<PathBuf>> =
				crate::Program::Rust::Chunk::Fn(Paths);

			Eliminated
		},
		Arc::new(move |Each: &Vec<PathBuf>| -> ErrorResultType<()> {
			let mut Args: Vec<String> = vec![
				"--edition".to_string(),
				"2024".to_string(),
				"--config".to_string(),
				"skip_children=true".to_string(),
			];

			for At in Each.iter() {
				Args.push(At.display().to_string());
			}

			let Borrowed: Vec<&str> =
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
