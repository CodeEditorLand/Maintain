//! # Facts::Ensure: verify facts and auto-regenerate them when stale
//!
//! ## Contract
//!
//! - `Auto(Root) -> Result<Outcome, String>`: effective mode is
//!   `LAND_FACTS_MODE` (`auto`, `check`, `off`; default `auto`) unless the
//!   current thread is read-only (`Facts::Read_Only::Active()`), in which case
//!   it is `check`.
//!   - `off`: returns immediately without reading anything.
//!   - `check`: verifies read-only and fails with the exact regeneration
//!     instruction when stale; never writes and never runs Rest.
//!   - `auto`: verifies; when fresh returns. When stale it takes the
//!     cross-process facts lock (`<Root>/Target/Facts.lock`), re-verifies
//!     (another process may have refreshed while waiting), runs the existing
//!     `Rest Fact` generator, invalidates the memo and re-verifies the deep
//!     check. A missing Rest binary, a failed run or facts that remain stale
//!     are refused with the problems and the exact instruction.
//! - `Auto_Gated(Root)`: `Auto` unless this build has the `Reactor` feature and
//!   `LAND_REACTOR_FACTS` is enabled, in which case the same ensure runs
//!   through `Facts::Proactor::Ensure_Sync` (a current-thread session); the
//!   build-driver call sites use this so the default path stays identical.
//! - `Auto_With_Mode` / `Auto_Cancellable` (crate-internal): the same protocol
//!   with the effective mode captured by the caller and, for the cancellable
//!   form, a cooperative cancel flag. `Facts::Proactor` uses them so a request
//!   admitted on an async worker keeps the caller's read-only/mode decision and
//!   can stop a running `Rest Fact` child through `Facts::Rest`.
//! - `Check(Root) -> Result<Outcome, String>`: read-only deep check; fails with
//!   the instruction when stale.
//! - `Outcome { Regenerated, Report }`: whether this call ran the generator and
//!   the final report.
//! - `MUST` be idempotent and safe for concurrent/reentrant callers: the
//!   in-process mutex serializes threads, the lock file serializes processes,
//!   and the second verification after acquiring the lock avoids duplicate
//!   generation.
//!
//! ## Limits
//!
//! - It does not build Rest; a missing or stale binary is a refusal naming the
//!   build command.
//! - The lock wait is bounded (30 minutes); a lock older than 45 minutes is
//!   treated as abandoned and removed.
//! - `Auto` checks the shallow tables (services, commands, channels,
//!   conditions, proxies) plus manifest/input/upstream digests; the final
//!   post-regeneration check is deep (adds schemas).

use std::{
	fs::OpenOptions,
	io::Write as _,
	path::{Path, PathBuf},
	sync::{
		Mutex,
		atomic::{AtomicBool, Ordering},
	},
	time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// Result of one ensure call.
#[derive(Clone, Debug)]
pub struct Outcome {
	/// Whether this call ran the Rest fact generator.
	pub Regenerated:bool,

	/// The final freshness report.
	pub Report:crate::Facts::Check::Report,
}

/// In-process serialization of ensure calls.
static SERIAL:Mutex<()> = Mutex::new(());

/// Lock wait before refusing.
const Lock_Wait:Duration = Duration::from_secs(1800);

/// Age after which a lock file is considered abandoned.
const Lock_Stale:Duration = Duration::from_secs(2700);

/// One held cross-process lock; removed on drop.
struct Lock {
	Path:PathBuf,
}

impl Drop for Lock {
	fn drop(&mut self) { let _ = std::fs::remove_file(&self.Path); }
}

/// Whether the caller asked the running ensure to stop.
fn Cancelled(Cancel:Option<&AtomicBool>) -> bool {
	Cancel.is_some_and(|Flag| Flag.load(Ordering::Relaxed))
}

/// Take the cross-process facts lock under `<Root>/Target`.
fn Take_Lock(Root:&Path, Cancel:Option<&AtomicBool>) -> Result<Lock, String> {
	let Target = Root.join("Target");

	std::fs::create_dir_all(&Target)
		.map_err(|Why| format!("facts lock dir {}: {Why}", Target.display()))?;

	let Path = Target.join("Facts.lock");

	let Deadline = Instant::now() + Lock_Wait;

	loop {
		if Cancelled(Cancel) {
			return Err(format!(
				"facts lock wait cancelled for {}",
				Path.display()
			));
		}

		match OpenOptions::new().write(true).create_new(true).open(&Path) {
			Ok(mut File) => {
				let _ = writeln!(
					File,
					"pid={} at={}",
					std::process::id(),
					SystemTime::now()
						.duration_since(UNIX_EPOCH)
						.map(|Each| Each.as_secs())
						.unwrap_or(0)
				);

				return Ok(Lock { Path });
			},

			Err(Why) if Why.kind() == std::io::ErrorKind::AlreadyExists => {
				let Stale = std::fs::metadata(&Path)
					.ok()
					.and_then(|Each| Each.modified().ok())
					.and_then(|Each| Each.elapsed().ok())
					.is_some_and(|Elapsed| Elapsed > Lock_Stale);

				if Stale {
					let _ = std::fs::remove_file(&Path);

					continue;
				}

				if Instant::now() >= Deadline {
					return Err(format!(
						"facts lock {} is held by another run; wait for it \
						 to finish or remove it when no facts regeneration \
						 is running",
						Path.display()
					));
				}

				std::thread::sleep(Duration::from_millis(250));
			},

			Err(Why) => {
				return Err(format!("facts lock {}: {Why}", Path.display()));
			},
		}
	}
}

/// The effective mode: `auto`, `check` or `off`.
pub(crate) fn Effective_Mode() -> String {
	if crate::Facts::Read_Only::Active() {
		return String::from("check");
	}

	std::env::var("LAND_FACTS_MODE")
		.unwrap_or_else(|_| String::from("auto"))
		.trim()
		.to_ascii_lowercase()
}

/// Verify only; fail with the regeneration instruction when stale.
///
/// # Errors
///
/// Returns the freshness summary and the regeneration instruction when any
/// problem is present.
pub fn Check(Root:&Path) -> Result<Outcome, String> {
	let Report = crate::Facts::Check::Fn(Root, true);

	if Report.Fresh {
		return Ok(Outcome { Regenerated:false, Report });
	}

	Err(format!(
		"Rest facts are stale: {}\nregenerate: {}",
		Report.Summary(),
		crate::Facts::Regen_Instruction()
	))
}

/// Verify and, when stale, regenerate through the existing Rest generator.
///
/// # Errors
///
/// Returns the freshness summary, the missing-binary/failed-run message and
/// the regeneration instruction.
pub fn Auto(Root:&Path) -> Result<Outcome, String> {
	Auto_With_Mode(Root, &Effective_Mode())
}

/// Ensure facts, routing through the opt-in `Facts::Proactor` session when this
/// build has the `Reactor` feature and `LAND_REACTOR_FACTS` is enabled;
/// otherwise run `Auto` unchanged.
///
/// The proactor runs on a current-thread runtime for the duration of the call
/// and falls back to `Auto` when already inside a Tokio runtime or when the
/// runtime cannot be built.
///
/// # Errors
///
/// Returns the same freshness/regeneration refusals as `Auto`.
pub fn Auto_Gated(Root:&Path) -> Result<Outcome, String> {
	#[cfg(feature = "Reactor")]
	{
		if crate::Facts::Proactor::Requested() {
			return crate::Facts::Proactor::Ensure_Sync(Root);
		}
	}

	Auto(Root)
}

/// Verify/regenerate with a mode captured by the caller on its own thread.
pub(crate) fn Auto_With_Mode(
	Root:&Path,
	Requested_Mode:&str,
) -> Result<Outcome, String> {
	Auto_With_Cancel(Root, Requested_Mode, None)
}

/// Verify/regenerate with a captured mode and a cooperative cancel flag.
///
/// The flag is checked while waiting for the in-process mutex and the
/// cross-process lock, before spawning `Rest Fact`, and by the cancellable
/// generator runner while the child is alive.
pub(crate) fn Auto_Cancellable(
	Root:&Path,
	Requested_Mode:&str,
	Cancel:&AtomicBool,
) -> Result<Outcome, String> {
	Auto_With_Cancel(Root, Requested_Mode, Some(Cancel))
}

fn Auto_With_Cancel(
	Root:&Path,
	Requested_Mode:&str,
	Cancel:Option<&AtomicBool>,
) -> Result<Outcome, String> {
	match Requested_Mode {
		"off" => {
			Ok(Outcome {
				Regenerated:false,
				Report:crate::Facts::Check::Report {
					Fresh:true,
					Problems:Vec::new(),
					Tables:0,
					Rows:0,
					Files:0,
				},
			})
		},

		"check" => {
			if Cancelled(Cancel) {
				return Err(String::from(
					"facts verification cancelled before start",
				));
			}

			let Outcome = Check(Root)?;

			if Cancelled(Cancel) {
				return Err(String::from("facts verification cancelled"));
			}

			Ok(Outcome)
		},

		_ => {
			if Cancelled(Cancel) {
				return Err(String::from(
					"facts regeneration cancelled before start",
				));
			}

			let _Serial =
				SERIAL.lock().unwrap_or_else(|Each| Each.into_inner());

			if Cancelled(Cancel) {
				return Err(String::from(
					"facts regeneration cancelled while waiting for another \
					 in-process run",
				));
			}

			let Report = crate::Facts::Check::Fn(Root, false);

			if Report.Fresh {
				return Ok(Outcome { Regenerated:false, Report });
			}

			println!("facts: {}", Report.Summary());

			let _Lock = Take_Lock(Root, Cancel)?;

			// Another process may have refreshed while this one waited.
			crate::Facts::Check::Invalidate();

			let Report = crate::Facts::Check::Fn(Root, false);

			if Report.Fresh {
				return Ok(Outcome { Regenerated:false, Report });
			}

			if Cancelled(Cancel) {
				return Err(String::from(
					"facts regeneration cancelled before running Rest Fact",
				));
			}

			let Run = match Cancel {
				Some(Flag) => crate::Facts::Rest::Run_Cancellable(Root, Flag),

				None => crate::Facts::Rest::Run(Root),
			};

			Run.map_err(|Why| {
				format!(
					"Rest facts are stale: {}\n{Why}\nregenerate: {}",
					Report.Summary(),
					crate::Facts::Regen_Instruction()
				)
			})?;

			crate::Facts::Check::Invalidate();

			let Report = crate::Facts::Check::Fn(Root, true);

			if !Report.Fresh {
				return Err(format!(
					"Rest facts are still stale after `Rest Fact`: {}\nregenerate: {}",
					Report.Summary(),
					crate::Facts::Regen_Instruction()
				));
			}

			println!("facts: regenerated ({})", Report.Summary());

			Ok(Outcome { Regenerated:true, Report })
		},
	}
}
