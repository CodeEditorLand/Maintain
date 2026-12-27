//! # Build::Transaction::Frontend::Run: skip, repair or run the frontend stage

use std::{
	collections::HashMap,
	path::{Path, PathBuf},
	sync::{
		Arc,
		OnceLock,
		atomic::{AtomicU64, Ordering},
	},
	time::Duration,
};

use super::{
	Fingerprint,
	Marker::{self, Marker as Record},
	Outputs,
	Sky_Digest,
};

/// Default age after which a leftover marker temp file may be pruned.
const DEFAULT_TEMP_GRACE_SECS:u64 = 300;

/// Whether the reactor build cache is enabled for this process.
fn Enabled() -> bool {
	!std::env::var("LAND_REACTOR_BUILD").ok().is_some_and(|Value| {
		matches!(
			Value.trim().to_ascii_lowercase().as_str(),
			"0" | "false" | "off" | "no" | "disabled"
		)
	})
}

/// Print one frontend-cache decision when tracing is on.
fn Trace(What:&str) {
	if Enabled() {
		Hosted::BestEffort_Stderr!(
			"[land-reactor-build] frontend-cache {What}"
		);
	}
}

/// First 12 hex characters of a digest, for trace lines.
fn Short(Digest:&str) -> &str { Digest.get(..12).unwrap_or(Digest) }

/// Where the marker lives and the counters shared by every stage in this
/// process.
#[derive(Clone)]
pub(crate) struct Context {
	/// Cache directory holding the marker file.
	pub(crate) Dir:PathBuf,

	/// Workspace root: relative cache overrides resolve against it.
	pub(crate) Workspace:PathBuf,

	/// Age after which a leftover marker temp file may be removed.
	pub(crate) Temp_Grace:Duration,

	/// Hit/repair/miss/skip/prune counters.
	pub(crate) Counters:Arc<Counters>,
}

impl Context {
	/// Resolve the cache context from the environment and `Root`.
	fn Of(Root:&Path) -> Self {
		let Workspace =
			Workspace_Root(Root).unwrap_or_else(|| Root.to_path_buf());

		let Dir = match std::env::var("LAND_REACTOR_FRONTEND_CACHE") {
			Ok(Explicit) if !Explicit.trim().is_empty() => {
				let Given = PathBuf::from(Explicit.trim());

				if Given.is_absolute() { Given } else { Workspace.join(Given) }
			},

			_ => {
				Workspace
					.join("Target")
					.join("build-reactor")
					.join("frontend-cache")
			},
		};

		Self {
			Dir,

			Workspace,

			Temp_Grace:std::env::var(
				"LAND_REACTOR_FRONTEND_CACHE_TEMP_GRACE_SECS",
			)
			.ok()
			.and_then(|Value| Value.trim().parse::<u64>().ok())
			.map(Duration::from_secs)
			.unwrap_or_else(|| Duration::from_secs(DEFAULT_TEMP_GRACE_SECS)),

			Counters:Global_Counters(),
		}
	}
}

/// Process-wide counters used by contexts resolved from the environment.
fn Global_Counters() -> Arc<Counters> {
	static GLOBAL:OnceLock<Arc<Counters>> = OnceLock::new();

	GLOBAL.get_or_init(|| Arc::new(Counters::default())).clone()
}

/// Fixed-size process counters: bounded memory regardless of cache size.
#[derive(Default)]
pub(crate) struct Counters {
	Hits:AtomicU64,

	Repairs:AtomicU64,

	Misses:AtomicU64,

	Skips:AtomicU64,

	Pruned:AtomicU64,
}

/// One point-in-time copy of the counters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Stats {
	/// Runs skipped because the inputs, Sky pages and frontend all matched.
	pub(crate) Hits:u64,

	/// Runs where only the materialization was repeated from unchanged Sky
	/// pages.
	pub(crate) Repairs:u64,

	/// Runs that executed the full stage because the marker was absent or
	/// stale, or an output was missing.
	pub(crate) Misses:u64,

	/// Runs that executed the full stage without caching because the inputs
	/// were volatile or unfingerprintable.
	pub(crate) Skips:u64,

	/// Leftover marker temp files removed.
	pub(crate) Pruned:u64,
}

impl Counters {
	/// Record one verified hit.
	fn Hit(&self) { self.Hits.fetch_add(1, Ordering::Relaxed); }

	/// Record one repair.
	fn Repair(&self) { self.Repairs.fetch_add(1, Ordering::Relaxed); }

	/// Record one miss.
	fn Miss(&self) { self.Misses.fetch_add(1, Ordering::Relaxed); }

	/// Record one uncacheable skip.
	fn Skip(&self) { self.Skips.fetch_add(1, Ordering::Relaxed); }

	/// Record removed temp files.
	fn Pruned(&self, Temps:u64) {
		self.Pruned.fetch_add(Temps, Ordering::Relaxed);
	}

	/// Copy every counter without blocking other stages.
	pub(crate) fn Snapshot(&self) -> Stats {
		Stats {
			Hits:self.Hits.load(Ordering::Relaxed),

			Repairs:self.Repairs.load(Ordering::Relaxed),

			Misses:self.Misses.load(Ordering::Relaxed),

			Skips:self.Skips.load(Ordering::Relaxed),

			Pruned:self.Pruned.load(Ordering::Relaxed),
		}
	}
}

/// The nearest ancestor of `Start` whose `Cargo.toml` declares a workspace.
fn Workspace_Root(Start:&Path) -> Option<PathBuf> {
	let mut Current = Some(Start);

	while let Some(Dir) = Current {
		if let Ok(Text) = std::fs::read_to_string(Dir.join("Cargo.toml")) {
			if Text.lines().any(|Line| Line.trim() == "[workspace]") {
				return Some(Dir.to_path_buf());
			}
		}

		Current = Dir.parent();
	}

	None
}

/// Run the frontend stage with the content-addressed skip cache.
///
/// Enabled by default (set `LAND_REACTOR_BUILD=0` to disable): with a stable
/// fingerprint, skips `Full` when the marker still matches the inputs, the Sky
/// pages and the materialized frontend; repairs by running only `Materialize`
/// when the Sky pages are unchanged but the frontend tree is missing or
/// altered; otherwise runs `Full` and records the marker on success. When
/// explicitly disabled, calls `Full` directly and touches no cache file. Cache
/// I/O never fails the stage.
pub(crate) fn Fn<E>(
	Root:&Path,

	Env:&HashMap<String, String>,

	Generator:Option<&Path>,

	Full:impl FnOnce() -> Result<(), E>,

	Materialize:impl FnOnce() -> Result<(), E>,
) -> Result<(), E> {
	if !Enabled() {
		return Full();
	}

	let Context = Context::Of(Root);

	Fn_With(&Context, Root, Env, Generator, Full, Materialize)
}

/// `Fn` with an explicit context; the testable core without env reads.
pub(crate) fn Fn_With<E>(
	Context:&Context,

	Root:&Path,

	Env:&HashMap<String, String>,

	Generator:Option<&Path>,

	Full:impl FnOnce() -> Result<(), E>,

	Materialize:impl FnOnce() -> Result<(), E>,
) -> Result<(), E> {
	let Some(Fingerprint) = Fingerprint::Fn(Root, Env, Generator) else {
		Context.Counters.Skip();

		Trace(
			"skip: volatile or missing inputs (time-based Increment or Rest \
			 tree absent)",
		);

		return Full();
	};

	let Sky = Root.join("Element/Sky/Target");

	let Output = Root.join("Element/Mountain/Target/frontend");

	let Seen = Marker::Read(&Context.Dir);

	let Current_Outputs = Outputs::Fn(&Output);

	let Current_Sky = Sky_Digest::Fn(&Sky);

	if let Some(Seen) = &Seen {
		if Seen.Fingerprint == Fingerprint {
			let Pages_Match = Current_Sky.as_deref() == Some(Seen.Sky.as_str());

			if Pages_Match
				&& Current_Outputs.as_deref() == Some(Seen.Outputs.as_str())
			{
				Context.Counters.Hit();

				Trace(&format!(
					"hit: Sky pages and Target/frontend unchanged (key {})",
					Short(&Fingerprint)
				));

				return Ok(());
			}

			if Pages_Match {
				Trace(&format!(
					"repair: Target/frontend rebuilt from unchanged Sky pages \
					 (key {})",
					Short(&Fingerprint)
				));

				Materialize()?;

				let Refreshed = Record {
					Fingerprint:Fingerprint.clone(),

					Sky:Seen.Sky.clone(),

					Outputs:Outputs::Fn(&Output)
						.unwrap_or_else(|| String::from("-")),
				};

				let (Recorded, Temps) =
					Marker::Write(&Context.Dir, &Refreshed, Context.Temp_Grace);

				Context.Counters.Repair();

				Context.Counters.Pruned(Temps);

				if Temps > 0 {
					Trace(&format!("gc: pruned {Temps} temp file(s)"));
				}

				if !Recorded {
					Trace("repair: marker not recorded");
				}

				return Ok(());
			}
		}
	}

	let Reason = match &Seen {
		None => "no marker",

		Some(Seen) if Seen.Fingerprint != Fingerprint => "inputs changed",

		Some(_) => "Sky pages or frontend outputs changed",
	};

	Trace(&format!("miss: {Reason} (key {})", Short(&Fingerprint)));

	Full()?;

	let Recorded = Record {
		Fingerprint,

		Sky:Sky_Digest::Fn(&Sky).unwrap_or_else(|| String::from("-")),

		Outputs:Outputs::Fn(&Output).unwrap_or_else(|| String::from("-")),
	};

	let (Written, Temps) =
		Marker::Write(&Context.Dir, &Recorded, Context.Temp_Grace);

	Context.Counters.Miss();

	Context.Counters.Pruned(Temps);

	if Temps > 0 {
		Trace(&format!("gc: pruned {Temps} temp file(s)"));
	}

	if Written {
		Trace("miss: recorded");
	} else {
		Trace("miss: not recorded");
	}

	Ok(())
}
