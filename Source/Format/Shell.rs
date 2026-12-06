//! # Format::Shell: format every shell script in one tree with `shfmt`
//!
//! ## What this is
//!
//! The batch call to `shfmt`, one argument list per batch, and the exit
//! code it returned.
//!
//! ## Why it exists
//!
//! A shell script has no compiler and no standard shape, so its formatting
//! is a tool's opinion rather than a rule this crate could state. `shfmt`
//! is the tool the tree already runs, it reads the indent from
//! `.editorconfig`, and it rewrites a file in place, so the whole module is
//! the call: one program, the batch it was handed, and the exit code it
//! returned.
//!
//! Placeholder: the formatting itself is `shfmt`'s, not this crate's. The
//! module retires the day the tree wants a shell formatter written in Rust;
//! that is a parser for a language with no grammar document, not a missing
//! API, and it is out of scope here.
//!
//! ## What it refuses
//!
//! - A per-file call: a spawn per script over this tree is minutes instead of
//!   seconds, so the paths arrive in batches and one call carries each batch.
//! - A failure that aborts the run: a script `shfmt` cannot parse is reported
//!   and the next batch still runs, which is what the ported script did and why
//!   one broken file never costs a whole formatting pass.
//! - An argument string: the paths stay a list, so no path is re-parsed by a
//!   shell and a name with a space is still one argument.
//!
//! Implementation detail: `Batch` is the chunk size, used only by `Fn`.

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use crate::Runtime::{Command, Error::Result::Type, Pool};

/// How many files one `shfmt` call receives.
const Batch:usize = 50;

/// Format every shell script in one tree.
pub fn Fn(LandRoot:&Path, Paths:&[PathBuf]) -> Type<()> {
	let Batches:Vec<Vec<PathBuf>> =
		Paths.chunks(Batch).map(|Each| Each.to_vec()).collect();

	let Root = LandRoot.to_path_buf();

	let Work = Arc::new(move |Each:&Vec<PathBuf>| -> Type<()> {
		let mut Args:Vec<String> = vec!["-w".to_string()];

		for At in Each.iter() {
			Args.push(At.display().to_string());
		}

		let Borrowed:Vec<&str> =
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
	});

	Pool::Async(Batches, Work)?;

	Ok(())
}
