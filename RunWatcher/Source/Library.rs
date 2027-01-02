//! # RunWatcher: the polling hot-reload watcher
//!
//! ## Contract
//!
//! - `Fn(WatchDirs, Callback) -> Type<()>`: start a background watcher over
//!   `WatchDirs` and return once the thread is running; `Callback` is invoked
//!   once for every detected batch of added, modified or removed files.
//! - `Start(WatchDirs, Callback, Period) -> Type<Handle::RunWatcherHandle>`:
//!   the same watcher with an explicit period and a handle whose `Stop` joins
//!   the thread. The thread is spawned through
//!   `Hosted::Execution::Spawn::Thread` (named `maintain-hot-reload-watcher`,
//!   platform default stack).
//! - `Attach(Root) -> Type<Attachment>`: attach the run's watcher to the
//!   configuration inputs that shape the development child, refresh
//!   `Target/Run/reload.signal` when one of them changes, and return the shared
//!   change generation the callback increments once per detected batch so a
//!   supervisor can restart the child on the same signal, together with the
//!   stop handle that joins the watcher when the run finishes.
//! - `Candidates(Root) -> Vec<String>`: the configuration paths that exist
//!   under `Root` and are watched: `.vscode/land-config.json` and the authored
//!   plus generated `.config/land` directory.
//! - `MUST` detect changes by comparing snapshots of file length and
//!   last-modified time (`Snapshot::Fn` and `Changed::Fn`), polling every
//!   `Watcher::Period::Fn` milliseconds.
//! - `MUST` print a note naming the changed files before invoking the callback
//!   (mechanism: `Report::Detail` in the loop).
//! - Refuses nothing when a watched path is absent; an absent or unreadable
//!   path simply contributes no entries to the snapshot.
//!
//! ## Limits
//!
//! - Polling, not native filesystem events: a change is observed at the next
//!   period boundary and two writes that preserve length and modification time
//!   are indistinguishable.
//! - The callback receives no arguments; the changed paths are printed by the
//!   watcher itself.
//! - `Fn` detaches the watcher thread; it lives until the process exits.
//!   `Attach` returns an `Attachment` whose handle stops and joins the thread
//!   when dropped, so a finished run leaves no watcher behind.
//! - The generation counts detected batches, not files: one batch of several
//!   changed files increments it once.
//!
//! Because: a Run with hot reload or watch mode enabled should observe its
//! configuration inputs instead of only forwarding `HOT_RELOAD`, `WATCH` and
//! `LIVE_RELOAD_PORT` to the child.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

pub mod Changed;

pub mod Handle;

pub mod Period;

pub mod Skip;

pub mod Snapshot;

pub mod Stamp;

/// The shared change generation a watcher increments for every detected batch.
pub type Generation = Arc<AtomicU64>;

/// One attached watcher: the shared change generation and its stop handle.
pub struct Attachment {
	/// The generation incremented for every detected batch.
	pub Generation: Generation,

	/// The running watcher thread; dropping it stops and joins the thread.
	Handle: Option<Handle::RunWatcherHandle>,
}

/// Start a background watcher over `WatchDirs` with the default period.
///
/// # Errors
///
/// Returns `Enum::ProcessStart` when the watcher thread cannot be spawned.
pub fn Fn(
	WatchDirs: &[String],

	Callback: impl Fn() + Send + 'static,
) -> RunErrorResultType<()> {
	match WatchDirs.is_empty() {
		true => {
			Report::Detail(
				Word::Note,
				&["Hot-reload watcher: no configuration paths to watch"],
			);

			return Ok(());
		},

		false => {},
	}

	Report::Detail(
		Word::Note,
		&[&format!(
			"Hot-reload watcher watching {} path(s): {}",
			WatchDirs.len(),
			WatchDirs.join(", ")
		)],
	);

	Start(WatchDirs, Callback, Period::Fn())?.Detach();

	Ok(())
}

/// Start a background watcher and return its stop handle.
///
/// # Errors
///
/// Returns `Enum::ProcessStart` when the watcher thread cannot be spawned.
pub fn Start(
	WatchDirs: &[String],

	Callback: impl Fn() + Send + 'static,

	Every: std::time::Duration,
) -> RunErrorResultType<Handle::RunWatcherHandle> {
	let Paths: Vec<String> = WatchDirs.to_vec();

	let Stop = Arc::new(AtomicBool::new(false));

	let Signal = Arc::clone(&Stop);

	Ok(Handle::RunWatcherHandle::New(
		Stop,
		Hosted::Execution::Spawn::Thread(
			"maintain-hot-reload-watcher",
			0,
			move || Loop(&Paths, Callback, Every, &Signal),
		)
		.map_err(|Cause| {
			RunErrorRunError::ProcessStart(format!(
				"Failed to start hot-reload watcher: {Cause}"
			))
		})?,
	))
}

/// Attach the run's watcher to the configuration inputs under `Root`.
///
/// A detected change refreshes `Target/Run/reload.signal` with a timestamp so
/// external dev tooling, and the log note the watcher prints, can tell that
/// the run must be restarted to apply the changed configuration. The returned
/// generation is incremented after the signal is written, so a supervisor
/// that observes the new value restarts against the refreshed signal. The
/// attachment's handle stops and joins the watcher when it is dropped.
///
/// # Errors
///
/// Returns `Enum::ProcessStart` when the watcher thread cannot be spawned.
pub fn Attach(Root: &std::path::Path) -> RunErrorResultType<Attachment> {
	let Dirs = Candidates(Root);

	let Signal = Root.join("Target/Run/reload.signal");

	let Counter: Generation = Arc::new(AtomicU64::new(0));

	let Shared = Arc::clone(&Counter);

	let Callback = move || {
		let Stamp = Hosted::Time::Now_Seconds::Fn();

		if let Err(Why) = Hosted::File::Writes::WriteChanged::Fn(
			&Signal,
			&format!("reload {Stamp}\n"),
		) {
			Hosted::BestEffort_Stderr!(
				"hot-reload signal {}: {Why}\n",
				Signal.display()
			);
		}

		Shared.fetch_add(1, Ordering::SeqCst);
	};

	match Dirs.is_empty() {
		true => {
			Report::Detail(
				Word::Note,
				&["Hot-reload watcher: no configuration paths to watch"],
			);

			return Ok(Attachment { Generation: Counter, Handle: None });
		},

		false => {},
	}

	Report::Detail(
		Word::Note,
		&[&format!(
			"Hot-reload watcher watching {} path(s): {}",
			Dirs.len(),
			Dirs.join(", ")
		)],
	);

	Ok(Attachment {
		Generation: Counter,
		Handle: Some(Start(&Dirs, Callback, Period::Fn())?),
	})
}

/// The configuration paths under `Root` that exist and should be watched.
pub fn Candidates(Root: &std::path::Path) -> Vec<String> {
	[Root.join(".vscode/land-config.json"), Root.join(".config/land")]
		.into_iter()
		.filter(|Each| Each.exists())
		.map(|Each| Each.display().to_string())
		.collect()
}

/// Poll snapshots until the stop flag is set, reporting each changed batch.
fn Loop(
	WatchDirs: &[String],

	Callback: impl Fn(),

	Every: std::time::Duration,

	Stop: &AtomicBool,
) {
	let mut Previous = Snapshot::Fn(WatchDirs);

	while !Stop.load(Ordering::SeqCst) {
		Sleep(Every, Stop);

		match Stop.load(Ordering::SeqCst) {
			true => break,

			false => {},
		}

		let Next = Snapshot::Fn(WatchDirs);

		let Changed = Changed::Fn(&Previous, &Next);

		match Changed.is_empty() {
			true => continue,

			false => {},
		}

		Report::Detail(
			Word::Note,
			&[&format!(
				"Hot-reload change detected in {} file(s)",
				Changed.len()
			)],
		);

		for Each in Changed.iter().take(8) {
			Report::Detail(Word::Note, &[&format!("  changed: {Each}")]);
		}

		Callback();

		Previous = Next;
	}
}

/// Sleep for `Every`, waking early when the stop flag is set.
fn Sleep(Every: std::time::Duration, Stop: &AtomicBool) {
	let Clock = Hosted::Time::System_Clock::System_Clock::New();

	let Deadline = Clock.Uptime().saturating_add(Every);

	while !Stop.load(Ordering::SeqCst) {
		let Now = Clock.Uptime();

		match Now >= Deadline {
			true => break,

			false => {
				std::thread::sleep(
					Deadline
						.saturating_sub(Now)
						.min(std::time::Duration::from_millis(25)),
				);
			},
		}
	}
}

#[cfg(test)]
mod Tests {
	include!("Tests.rs");
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, AtomicU64, Ordering},
};

use Evidential::Record::Word::Enum::RecordWord as Word;
use ::Runtime::Report;
use ::RunError::{Result::RunErrorResultType, RunErrorRunError};
