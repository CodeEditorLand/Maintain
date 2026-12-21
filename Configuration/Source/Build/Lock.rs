//! # Build::Lock: one real build per store
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>) -> Result<Guard, Enum>`: creates
//!   `<LandRoot>/Target/Knowledge.build.lock` atomically (`create_new`) and
//!   writes the current pid into it.
//! - Refuses when the lock file already exists: the refusal names the owner pid
//!   read from the file (or `unknown` when unreadable) and the lock path, so a
//!   second `Maintain Build` stops before it contends on `Knowledge.redb`
//!   (mechanism: `create_new` + `Enum::Refused`).
//! - `Guard` removes the lock file when dropped, including on error paths.
//!
//! ## Limits
//!
//! - A crashed build leaves the lock file behind; the refusal names the path so
//!   it can be removed by hand. Does not test whether the recorded pid is
//!   alive.

use std::{
	fs::{File, OpenOptions},
	io::Write,
	path::{Path, PathBuf},
};

use crate::Runtime::Error::Enum;

/// Removes the lock file when the build finishes or fails.
pub struct Guard {
	/// The lock file path that this guard owns.
	Path:PathBuf,
}

impl Drop for Guard {
	fn drop(&mut self) { let _ = std::fs::remove_file(&self.Path); }
}

/// Acquire the per-store build lock under `<LandRoot>/Target`.
///
/// # Errors
///
/// Returns `Enum::Refused` when another build holds the lock (the message names
/// the owner pid and the lock path) or when the lock file cannot be created.
pub fn Fn(LandRoot:&Path) -> Result<Guard, Enum> {
	let Target = LandRoot.join("Target");

	let Lock = Target.join("Knowledge.build.lock");

	match OpenOptions::new().write(true).create_new(true).open(&Lock) {
		Ok(mut File) => {
			let _ = write!(File, "{}\n", std::process::id());

			Ok(Guard { Path:Lock })
		},

		Err(Cause) if Cause.kind() == std::io::ErrorKind::AlreadyExists => {
			let Owner = std::fs::read_to_string(&Lock)
				.ok()
				.map(|Text| Text.trim().to_string())
				.filter(|Text| !Text.is_empty())
				.unwrap_or_else(|| String::from("unknown"));

			Err(Enum::Refused(format!(
				"another Maintain Build (pid {}) holds the build lock {}; wait for \
				 it to finish or remove the lock file if the process is gone",
				Owner,
				Lock.display()
			)))
		},

		Err(Cause) => {
			Err(Enum::Refused(format!(
				"cannot create the build lock {}: {}",
				Lock.display(),
				Cause
			)))
		},
	}
}

/// Reject a second `Fn` call while the first guard is alive, and allow one
/// after the guard drops.
#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn SecondAcquireIsRefusedUntilTheFirstGuardDrops() {
		let Root = std::env::temp_dir()
			.join(format!("maintain-build-lock-{}", std::process::id()));

		let _ = std::fs::create_dir_all(Root.join("Target"));

		let First = Fn(&Root).expect("first lock");

		let Second = Fn(&Root);

		assert!(Second.is_err(), "second build must be refused");

		let Message = Second.err().unwrap().to_string();

		assert!(
			Message.contains("holds the build lock"),
			"refusal names the lock: {Message}"
		);

		assert!(
			Message.contains(&std::process::id().to_string()),
			"refusal names the owner pid: {Message}"
		);

		drop(First);

		let Third = Fn(&Root);

		assert!(Third.is_ok(), "lock is free after the guard drops");

		drop(Third);

		let _ = std::fs::remove_dir_all(&Root);
	}
}
