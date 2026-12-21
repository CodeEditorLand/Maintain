//! # Build::Lock: one real build per tree
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>) -> Result<Guard, Enum>`: opens
//!   `<LandRoot>/Target/Build.lock`, takes an exclusive advisory lock
//!   on it (`File::try_lock`) and writes the current pid into the file.
//! - Refuses when another live build holds the lock: the refusal names the owner
//!   pid read from the file and the lock path (mechanism:
//!   `TryLockError::WouldBlock` + `Enum::Refused`).
//! - **Stale lock recovery (R18)**: the lock is the OS advisory lock, released
//!   by the kernel when the owning process exits (including SIGTERM/SIGKILL), so
//!   a lock file left behind by a killed build is taken over automatically - the
//!   file is rewritten with the new pid - and no manual removal is needed.
//! - **R17**: the lock lives at `Target/Build.lock`, not keyed to
//!   `Knowledge.redb`; the build path's lock does not depend on the store.
//! - `Guard` keeps the file open for the build's lifetime and removes the lock
//!   file on drop; the kernel releases the lock when the file closes.
//!
//! ## Limits
//!
//! - Advisory only: a process that opens the file without `try_lock` (an older
//!   Maintain binary) does not see the lock; every current build uses `Fn`.
//! - A build killed between opening the file and writing its pid leaves an empty
//!   file; the next build takes it over and writes its own pid.

use std::{
	fs::{File, OpenOptions, TryLockError},
	io::{Read, Seek, SeekFrom, Write},
	path::{Path, PathBuf},
};

use crate::Runtime::Error::Enum;

/// Holds the lock file open (and therefore locked) until the build finishes.
pub struct Guard {
	/// The lock file path that this guard owns.
	Path:PathBuf,

	/// The open file whose advisory lock is held; closing it releases the lock.
	_File:File,
}

impl Drop for Guard {
	fn drop(&mut self) { let _ = std::fs::remove_file(&self.Path); }
}

/// Acquire the per-store build lock under `<LandRoot>/Target`.
///
/// # Errors
///
/// Returns `Enum::Refused` when another live build holds the lock (the message
/// names the owner pid and the lock path) or when the lock file cannot be
/// opened or locked.
pub fn Fn(LandRoot:&Path) -> Result<Guard, Enum> {
	let Target = LandRoot.join("Target");

	let Lock = Target.join("Build.lock");

	let mut File = OpenOptions::new()
		.read(true)
		.write(true)
		.create(true)
		.truncate(false)
		.open(&Lock)
		.map_err(|Cause| {
			Enum::Refused(format!(
				"cannot open the build lock {}: {}",
				Lock.display(),
				Cause
			))
		})?;

	match File.try_lock() {
		Ok(()) => {
			let _ = File.set_len(0);

			let _ = File.seek(SeekFrom::Start(0));

			let _ = write!(File, "{}\n", std::process::id());

			let _ = File.flush();

			Ok(Guard { Path:Lock, _File:File })
		},

		Err(TryLockError::WouldBlock) => {
			let mut Owner = String::new();

			let _ = File.read_to_string(&mut Owner);

			let Owner = Owner.trim().to_string();

			let Owner = match Owner.is_empty() {
				true => String::from("unknown"),

				false => Owner,
			};

			Err(Enum::Refused(format!(
				"another Maintain Build (pid {}) holds the build lock {}; wait for \
				 it to finish",
				Owner,
				Lock.display()
			)))
		},

		Err(TryLockError::Error(Cause)) => Err(Enum::Refused(format!(
			"cannot lock the build lock {}: {}",
			Lock.display(),
			Cause
		))),
	}
}

/// Reject a second `Fn` call while the first guard is alive, allow one after the
/// guard drops, and take over a stale lock file left by a dead build.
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

	#[test]
	fn StaleLockFileFromADeadBuildIsTakenOver() {
		let Root = std::env::temp_dir().join(format!(
			"maintain-build-stale-lock-{}",
			std::process::id()
		));

		let _ = std::fs::create_dir_all(Root.join("Target"));

		// A killed build leaves the file behind with its pid, but no live
		// process holds the advisory lock.
		let _ = std::fs::write(
			Root.join("Target/Build.lock"),
			"999999\n",
		);

		let Taken = Fn(&Root);

		assert!(
			Taken.is_ok(),
			"a stale lock file must be taken over: {:?}",
			Taken.err().map(|Each| Each.to_string())
		);

		let Text =
			std::fs::read_to_string(Root.join("Target/Build.lock"))
				.unwrap();

		assert_eq!(Text.trim(), std::process::id().to_string());

		drop(Taken);

		let _ = std::fs::remove_dir_all(&Root);
	}
}
