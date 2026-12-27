//! # Facts::Rest: locate and run the existing Rest fact generator
//!
//! ## Contract
//!
//! - `Binary(Root) -> Option<PathBuf>`: the Rest executable to run.
//!   `LAND_REST_BIN` wins when set; otherwise the first existing candidate
//!   under `Element/Rest/Target/{debug,release}` and `Target/{debug,release}`.
//! - `Run(Root) -> Result<(), String>`: runs `<binary> Fact` with working
//!   directory `Element/Rest`, inherits stdio and refuses a non-zero exit with
//!   the status in the message.
//! - `Run_Cancellable(Root, Cancel) -> Result<(), String>`: the same run, but
//!   the child is polled at a bounded interval; when `Cancel` becomes true the
//!   child is killed and the run refuses with the cancellation message. Used by
//!   `Facts::Ensure::Auto_Cancellable` (and so by `Facts::Proactor`).
//! - Refuses a missing binary with the exact build and regeneration
//!   instruction; it never invokes cargo or any build system itself.
//!
//! ## Limits
//!
//! - The binary must be built from the current Rest sources to emit the fact
//!   manifest and the staged atomic write; a stale binary runs its old write
//!   path and the post-run freshness check reports the remaining problems.
//! - No environment beyond the inherited process environment is set; the caller
//!   runs from the resolved Land root.

use std::{
	path::{Path, PathBuf},
	process::Command,
	sync::atomic::{AtomicBool, Ordering},
	time::Duration,
};

/// Interval between child liveness checks for a cancellable run.
const Poll:Duration = Duration::from_millis(25);

/// The Rest executable candidates in priority order.
fn Candidates(Root:&Path) -> Vec<PathBuf> {
	let Suffix = std::env::consts::EXE_SUFFIX;

	[
		Root.join("Element/Rest/Target/debug").join(format!("Rest{Suffix}")),
		Root.join("Element/Rest/Target/release").join(format!("Rest{Suffix}")),
		Root.join("Target/debug").join(format!("Rest{Suffix}")),
		Root.join("Target/release").join(format!("Rest{Suffix}")),
	]
	.to_vec()
}

/// The Rest executable to run, when one exists.
pub fn Binary(Root:&Path) -> Option<PathBuf> {
	if let Some(Override) = std::env::var_os("LAND_REST_BIN") {
		let Path = PathBuf::from(Override);

		if Path.is_file() {
			return Some(Path);
		}
	}

	Candidates(Root).into_iter().find(|Each| Each.is_file())
}

/// Run the existing `Rest Fact` generator from `Element/Rest`.
///
/// # Errors
///
/// Returns the missing-binary instruction, or the spawn or non-zero exit
/// status with the binary path.
pub fn Run(Root:&Path) -> Result<(), String> {
	let Binary = Binary(Root).ok_or_else(|| {
		format!(
			"Rest binary not found (looked in Element/Rest/Target and Target); \
			 build it first: cargo build -p Rest --bin Rest"
		)
	})?;

	let Directory = Root.join("Element/Rest");

	println!(
		"facts: regenerating stale Rest facts via {} Fact (cwd {})",
		Binary.display(),
		Directory.display()
	);

	let Status = Command::new(&Binary)
		.arg("Fact")
		.current_dir(&Directory)
		.status()
		.map_err(|Why| format!("run {} Fact: {Why}", Binary.display()))?;

	match Status.success() {
		true => Ok(()),

		false => {
			Err(format!(
				"{} Fact failed with {Status}; fix the scan error and rerun \
			 `Maintain Facts`",
				Binary.display()
			))
		},
	}
}

/// Run the existing `Rest Fact` generator and stop it when `Cancel` is set.
///
/// # Errors
///
/// Returns the missing-binary instruction, the spawn/wait error, the non-zero
/// exit status or the cancellation message.
pub fn Run_Cancellable(Root:&Path, Cancel:&AtomicBool) -> Result<(), String> {
	let Binary = Binary(Root).ok_or_else(|| {
		format!(
			"Rest binary not found (looked in Element/Rest/Target and Target); \
			 build it first: cargo build -p Rest --bin Rest"
		)
	})?;

	let Directory = Root.join("Element/Rest");

	println!(
		"facts: regenerating stale Rest facts via {} Fact (cwd {})",
		Binary.display(),
		Directory.display()
	);

	let mut Child = Command::new(&Binary)
		.arg("Fact")
		.current_dir(&Directory)
		.spawn()
		.map_err(|Why| format!("run {} Fact: {Why}", Binary.display()))?;

	loop {
		match Child.try_wait() {
			Ok(Some(Status)) => {
				return match Status.success() {
					true => Ok(()),

					false => {
						Err(format!(
							"{} Fact failed with {Status}; fix the scan error \
							 and rerun `Maintain Facts`",
							Binary.display()
						))
					},
				};
			},

			Ok(None) => {
				if Cancel.load(Ordering::Relaxed) {
					let _ = Child.kill();
					let _ = Child.wait();

					return Err(format!("{} Fact cancelled", Binary.display()));
				}

				std::thread::sleep(Poll);
			},

			Err(Why) => {
				let _ = Child.kill();
				let _ = Child.wait();

				return Err(format!("wait {} Fact: {Why}", Binary.display()));
			},
		}
	}
}
