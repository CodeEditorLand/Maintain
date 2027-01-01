//! # Build::Transaction::Lock: one real build per tree
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>) -> Result<Guard, Enum>`: opens
//!   `<LandRoot>/Target/Build.lock`, takes an exclusive advisory lock on it
//!   (`File::try_lock`) and writes the current pid into the file. It also holds
//!   the shared-cache build lease
//!   `<Hosted::Cache::Shared::Root(<LandRoot>)>/Build.lock` with the same
//!   exclusive advisory lock and pid, so one real build at a time mutates the
//!   shared cache across worktrees and agents of one checkout; when the shared
//!   cache base cannot be created or opened the per-tree lock alone guards the
//!   build.
//! - Refuses when another live build holds either lock: the refusal names the
//!   owner pid read from the file and the lock path (mechanism:
//!   `TryLockError::WouldBlock` + `Enum::Refused`).
//! - **Stale lock recovery (R18)**: the lock is the OS advisory lock, released
//!   by the kernel when the owning process exits (including SIGTERM/SIGKILL),
//!   so a lock file left behind by a killed build is taken over automatically -
//!   the file is rewritten with the new pid - and no manual removal is needed.
//! - **R17**: the lock lives at `Target/Build.lock`, not keyed to
//!   `Knowledge.redb`; the build path's lock does not depend on the store.
//! - `Guard` keeps both files open for the build's lifetime and removes the
//!   lock files on drop; the kernel releases the locks when the files close.
//!
//! ## Limits
//!
//! - Advisory only: a process that opens the file without `try_lock` (an older
//!   Maintain binary) does not see the lock; every current build uses `Fn`.
//! - A build killed between opening the file and writing its pid leaves an
//!   empty file; the next build takes it over and writes its own pid.
//! - The shared build lease serializes full `Maintain Build` runs only; direct
//!   stage verbs (`Codegen`, `Regenerate`, `Derivations`) coordinate shared
//!   cache writes through `Hosted::Cache::Manager` locks and per-slot leases.

/// Acquire the per-store build lock under `<LandRoot>/Target`.
///
/// # Errors
///
/// Returns `Enum::Refused` when another live build holds the lock (the message
/// names the owner pid and the lock path) or when the lock file cannot be
/// opened or locked.
pub fn Fn(LandRoot:&Path) -> Result<Guard::LockGuardRow, RuntimeErrorEnum> {

	let Target =
		LandRoot.join(Common::Profile::Layout::Build::TargetDirectory::Const);

	let Lock = Target.join("Build.lock");

	let mut File = OpenOptions::new()
		.read(true)
		.write(true)
		.create(true)
		.truncate(false)
		.open(&Lock)
		.map_err(|Cause| {
			RuntimeErrorEnum::Refused(format!(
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

			let Shared = Shared_Lease(LandRoot)?;

			Ok(Guard::LockGuardRow {
				Path:Lock,

				_File:File,

				Shared_Path:Shared.as_ref().map(|(Path, _)| Path.clone()),

				_Shared:Shared.map(|(_, File)| File),
			})
		},

		Err(TryLockError::WouldBlock) => {
			let mut Owner = String::new();

			let _ = File.read_to_string(&mut Owner);

			let Owner = Owner.trim().to_string();

			Err(RuntimeErrorEnum::Refused(format!(
				"another Maintain Build (pid {}) holds the build lock {}; wait for \
				 it to finish",
				(match Owner.is_empty() {
					true => String::from("unknown"),

					false => Owner,
				}),

				Lock.display()
			)))
		},

		Err(TryLockError::Error(Cause)) => {
			Err(RuntimeErrorEnum::Refused(format!(
				"cannot lock the build lock {}: {}",

				Lock.display(),

				Cause
			)))
		},
	}
}

/// Acquire the shared-cache build lease when the shared base is usable.
///
/// Contention is `Err(Enum::Refused)` naming the owner pid and lock path; an
/// unusable shared base is `Ok(None)` so the per-tree lock still guards the
/// build and cache I/O stays best effort.
fn Shared_Lease(LandRoot:&Path) -> Result<Option<(PathBuf, File)>, RuntimeErrorEnum> {

	let Dir = Hosted::Cache::Shared::Root(LandRoot);

	if std::fs::create_dir_all(&Dir).is_err() {
		return Ok(None);
	}

	let Lock = Dir.join("Build.lock");

	let mut File = match OpenOptions::new()
		.read(true)
		.write(true)
		.create(true)
		.truncate(false)
		.open(&Lock)

	{
		Ok(File) => File,

		Err(_) => return Ok(None),
	};

	match File.try_lock() {
		Ok(()) => {
			let _ = File.set_len(0);

			let _ = File.seek(SeekFrom::Start(0));

			let _ = write!(File, "{}\n", std::process::id());

			let _ = File.flush();

			Ok(Some((Lock, File)))
		},

		Err(TryLockError::WouldBlock) => {
			let mut Owner = String::new();

			let _ = File.read_to_string(&mut Owner);

			let Owner = Owner.trim().to_string();

			Err(RuntimeErrorEnum::Refused(format!(
				"another Maintain Build (pid {}) holds the shared build lease {}; wait for it to finish",

				(match Owner.is_empty() {
					true => String::from("unknown"),

					false => Owner,
				}),

				Lock.display()
			)))
		},

		Err(TryLockError::Error(_)) => Ok(None),
	}
}

pub mod Guard;

#[cfg(test)]
mod Test;

use std::{
	fs::{
		File,
		OpenOptions,
		TryLockError,
	},
	io::{
		Read,
		Seek,
		SeekFrom,
		Write,
	},
	path::{
		Path,
		PathBuf,
	},
};

use ::Generator::Runtime::Error::RuntimeErrorEnum;
