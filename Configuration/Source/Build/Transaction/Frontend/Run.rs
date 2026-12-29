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

/// Print one frontend-cache decision when tracing is on.
fn Trace(What:&str) {
	if Hosted::Cache::Enabled::Fn() {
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
		let Workspace = Hosted::File::Workspace_Root::Fn(Root)
			.unwrap_or_else(|| Root.to_path_buf());

		let Dir = match Hosted::Environment::Read::String(
			"LAND_REACTOR_FRONTEND_CACHE",
		) {
			Some(Explicit) if !Explicit.trim().is_empty() => {
				let Given = PathBuf::from(Explicit.trim());

				if Given.is_absolute() { Given } else { Workspace.join(Given) }
			},

			_ => Hosted::Cache::Shared::Root(&Workspace).join("frontend-cache"),
		};

		Self {
			Dir,

			Workspace,

			Temp_Grace:Hosted::Environment::Read::String(
				"LAND_REACTOR_FRONTEND_CACHE_TEMP_GRACE_SECS",
			)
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

/// Cache decision of one frontend stage run.
struct Decision {
	Cache:Hosted::Stage::Cache_Status,

	Why:Hosted::Stage::Why_Rebuilt,

	Fingerprint:Option<String>,

	Output_Digest:Option<String>,
}

impl Decision {
	fn New(
		Cache:Hosted::Stage::Cache_Status,

		Why:Hosted::Stage::Why_Rebuilt,
	) -> Self {
		Decision { Cache, Why, Fingerprint:None, Output_Digest:None }
	}

	fn With_Fingerprint(mut self, Fingerprint:String) -> Self {
		self.Fingerprint = Some(Fingerprint);

		self
	}

	fn With_Output(mut self, Output:Option<String>) -> Self {
		self.Output_Digest = Output;

		self
	}
}

/// Run the frontend stage with the content-addressed skip cache.
///
/// Enabled by default (set `LAND_REACTOR_BUILD=0` to disable): with a stable
/// fingerprint, skips `Full` when the marker still matches the inputs, the Sky
/// pages and the materialized frontend; restores missing or altered Sky pages
/// from the verified content-addressed archive (removing stale extras and
/// re-verifying the recorded Sky digest) before the repair path; repairs by
/// running only `Materialize` when the Sky pages are unchanged but the frontend
/// tree is missing or altered; otherwise runs `Full`, captures the built Sky
/// pages as verified objects and records the marker on success. A corrupt,
/// missing or incomplete archive falls through to `Full`. When explicitly
/// disabled, calls `Full` directly and touches no cache file. Cache I/O never
/// fails the stage.
pub(crate) fn Fn<E>(
	Root:&Path,

	Env:&HashMap<String, String>,

	Generator:Option<&Path>,

	Full:impl FnOnce() -> Result<(), E>,

	Materialize:impl FnOnce() -> Result<(), E>,
) -> Result<(), E> {
	let ((Outcome, Decision), Measured) = Hosted::Stage::Measure(|| {
		if !Hosted::Cache::Enabled::Fn() {
			let Outcome = Full();

			let Decision = Decision::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Cache_Disabled,
			);

			return (Outcome, Decision);
		}

		let Context = Context::Of(Root);

		Fn_With_Decision(&Context, Root, Env, Generator, Full, Materialize)
	});

	let Detail = match &Outcome {
		Ok(()) => {
			let mut Detail = Hosted::Stage::Detail::New(
				Decision.Cache,
				Decision.Why,
			)
			.With_Changed(matches!(
				Decision.Cache,
				Hosted::Stage::Cache_Status::Miss
					| Hosted::Stage::Cache_Status::Repair
			));

			if let Some(Digest) = &Decision.Fingerprint {
				Detail = Detail.With_Input(Digest.clone());
			}

			if let Some(Digest) = &Decision.Output_Digest {
				Detail = Detail.With_Output(Digest.clone());
			}

			Detail
		},

		Err(_) => {
			let mut Detail = Hosted::Stage::Detail::New(
				Decision.Cache,
				Decision.Why,
			)
			.With_Success(false);

			if let Some(Digest) = &Decision.Fingerprint {
				Detail = Detail.With_Input(Digest.clone());
			}

			if let Some(Digest) = &Decision.Output_Digest {
				Detail = Detail.With_Output(Digest.clone());
			}

			Detail
		},
	};

	::Generator::Stage::Record(
		"Maintain.Frontend",
		"Element/Maintain/Configuration/Source/Build/Transaction/Frontend/Run.rs",
		Measured,
		Detail,
	);

	Outcome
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
	Fn_With_Decision(Context, Root, Env, Generator, Full, Materialize).0
}

/// `Fn_With` that also returns the cache decision for stage telemetry.
fn Fn_With_Decision<E>(
	Context:&Context,

	Root:&Path,

	Env:&HashMap<String, String>,

	Generator:Option<&Path>,

	Full:impl FnOnce() -> Result<(), E>,

	Materialize:impl FnOnce() -> Result<(), E>,
) -> (Result<(), E>, Decision) {
	let Some(Fingerprint) = Fingerprint::Fn(Root, Env, Generator) else {
		Context.Counters.Skip();

		Trace(
			"skip: volatile or missing inputs (time-based Increment or Rest \
			 tree absent)",
		);

		let Outcome = Full();

		return (
			Outcome,
			Decision::New(
				Hosted::Stage::Cache_Status::Skip,
				Hosted::Stage::Why_Rebuilt::Uncacheable,
			),
		);
	};

	let Sky = Root.join("Element/Sky/Target");

	let Output = Root.join("Element/Mountain/Target/frontend");

	let Manager = Marker::Manager_Of(&Context.Dir, Context.Temp_Grace);

	// Hold an advisory slot lease for the whole decision, Sky restore, repair
	// or capture so a concurrent collection never evicts the record or its
	// objects under this run.
	let _Lease = Marker::Lease(&Context.Dir, &Fingerprint, Context.Temp_Grace);

	let Seen = Marker::Read(&Context.Dir, &Fingerprint);

	let Current_Outputs = Outputs::Fn(&Output);

	let mut Current_Sky = Sky_Digest::Fn(&Sky);

	if let Some(Seen) = &Seen {
		if Current_Sky.as_deref() != Some(Seen.Sky.as_str())
			&& Seen.Sky != "-"
			&& Outputs::Restore_Sky(&Manager, &Sky, Seen)
		{
			Current_Sky = Some(Seen.Sky.clone());

			Trace(&format!(
				"repair: restored Sky pages from verified cache objects (key {})",
				Short(&Fingerprint)
			));
		}
	}

	if let Some(Seen) = &Seen {
		let Pages_Match = Current_Sky.as_deref() == Some(Seen.Sky.as_str());

		if Pages_Match
			&& Current_Outputs.as_deref() == Some(Seen.Outputs.as_str())
		{
			Context.Counters.Hit();

			Trace(&format!(
				"hit: Sky pages and Target/frontend unchanged (key {})",
				Short(&Fingerprint)
			));

			return (
				Ok(()),
				Decision::New(
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
				)
				.With_Fingerprint(Fingerprint)
				.With_Output(Current_Outputs),
			);
		}

		if Pages_Match {
			Trace(&format!(
				"repair: Target/frontend rebuilt from unchanged Sky pages \
				 (key {})",
				Short(&Fingerprint)
			));

			if let Err(Why) = Materialize() {
				return (
					Err(Why),
					Decision::New(
						Hosted::Stage::Cache_Status::Repair,
						Hosted::Stage::Why_Rebuilt::Output_Missing,
					)
					.With_Fingerprint(Fingerprint),
				);
			}

			let Refreshed = Record {
				Fingerprint:Fingerprint.clone(),

				Sky:Seen.Sky.clone(),

				Outputs:Outputs::Fn(&Output)
					.unwrap_or_else(|| String::from("-")),

				Sky_Files:Seen.Sky_Files.clone(),
			};

			let (Recorded, Temps) =
				Marker::Write(&Context.Dir, &Refreshed, Context.Temp_Grace);

			let Collected = Marker::Collect(
				&Context.Dir,
				&Refreshed.Fingerprint,
				Context.Temp_Grace,
			);

			Context.Counters.Repair();

			Context.Counters.Pruned(Temps + Collected);

			if Temps > 0 {
				Trace(&format!("gc: pruned {Temps} temp file(s)"));
			}

			if Collected > 0 {
				Trace(&format!(
					"gc: collected {Collected} orphan Sky object(s)"
				));
			}

			if !Recorded {
				Trace("repair: marker not recorded");
			}

			return (
				Ok(()),
				Decision::New(
					Hosted::Stage::Cache_Status::Repair,
					Hosted::Stage::Why_Rebuilt::Output_Missing,
				)
				.With_Fingerprint(Fingerprint)
				.With_Output(Some(Refreshed.Outputs)),
			);
		}
	}

	let Reason = match &Seen {
		None => "no marker or inputs changed",

		Some(_) => "Sky pages or frontend outputs changed",
	};

	let Why = match &Seen {
		None => Hosted::Stage::Why_Rebuilt::Cold,

		Some(_) => Hosted::Stage::Why_Rebuilt::Output_Changed,
	};

	Trace(&format!("miss: {Reason} (key {})", Short(&Fingerprint)));

	if let Err(Error) = Full() {
		return (
			Err(Error),
			Decision::New(Hosted::Stage::Cache_Status::Miss, Why)
				.With_Fingerprint(Fingerprint),
		);
	}

	let (Sky_Value, Sky_Files) = match Outputs::Capture_Sky(&Manager, &Sky) {
		Some((Digest, Rows)) => (Digest, Rows),

		None => (String::from("-"), Vec::new()),
	};

	let Recorded = Record {
		Fingerprint,

		Sky:Sky_Value,

		Outputs:Outputs::Fn(&Output).unwrap_or_else(|| String::from("-")),

		Sky_Files,
	};

	let (Written, Temps) =
		Marker::Write(&Context.Dir, &Recorded, Context.Temp_Grace);

	let Collected = Marker::Collect(
		&Context.Dir,
		&Recorded.Fingerprint,
		Context.Temp_Grace,
	);

	Context.Counters.Miss();

	Context.Counters.Pruned(Temps + Collected);

	if Temps > 0 {
		Trace(&format!("gc: pruned {Temps} temp file(s)"));
	}

	if Collected > 0 {
		Trace(&format!("gc: collected {Collected} orphan Sky object(s)"));
	}

	if Written {
		Trace("miss: recorded");
	} else {
		Trace("miss: not recorded");
	}

	(
		Ok(()),
		Decision::New(Hosted::Stage::Cache_Status::Miss, Why)
			.With_Fingerprint(Recorded.Fingerprint)
			.With_Output(Some(Recorded.Outputs)),
	)
}
