//! # Build::Transaction::Bundle::Cache::Run: skip, repair or run the workbench bundle stage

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

use super::{Fingerprint, Marker, Outputs};
use crate::Build::Transaction::Bundle::Contract::Request::Struct as Request;

/// Default age after which a leftover cache temp file may be pruned.
const DEFAULT_TEMP_GRACE_SECS:u64 = 300;

/// Default maximum number of bundle records kept (`0` disables the cap).
const DEFAULT_MAX_RECORDS:usize = 8;

/// Whether the reactor build cache is enabled for this process.
fn Enabled() -> bool {
	!std::env::var("LAND_REACTOR_BUILD").ok().is_some_and(|Value| {
		matches!(
			Value.trim().to_ascii_lowercase().as_str(),
			"0" | "false" | "off" | "no" | "disabled"
		)
	})
}

/// Print one bundle-cache decision when tracing is on.
fn Trace(What:&str) {
	if Enabled() {
		Hosted::BestEffort_Stderr!("[land-reactor-build] bundle-cache {What}");
	}
}

/// First 12 hex characters of a digest, for trace lines.
fn Short(Digest:&str) -> &str { Digest.get(..12).unwrap_or(Digest) }

/// Where the markers and blobs live and the counters shared by every stage in
/// this process.
#[derive(Clone)]
pub(crate) struct Context {
	/// Cache directory holding the marker records and `blobs/`.
	pub(crate) Dir:PathBuf,

	/// Workspace root: relative cache overrides resolve against it.
	pub(crate) Workspace:PathBuf,

	/// Age after which a leftover cache temp file or orphan blob may be
	/// removed.
	pub(crate) Temp_Grace:Duration,

	/// Maximum number of per-fingerprint records kept; `0` means unbounded.
	pub(crate) Max_Records:usize,

	/// Hit/repair/miss/skip/prune counters.
	pub(crate) Counters:Arc<Counters>,
}

impl Context {
	/// Resolve the cache context from the environment and `Root`.
	fn Of(Root:&Path) -> Self {
		let Workspace = Hosted::File::Workspace_Root::Fn(Root)
			.unwrap_or_else(|| Root.to_path_buf());

		let Dir = match std::env::var("LAND_REACTOR_BUNDLE_CACHE") {
			Ok(Explicit) if !Explicit.trim().is_empty() => {
				let Given = PathBuf::from(Explicit.trim());

				if Given.is_absolute() { Given } else { Workspace.join(Given) }
			},

			_ => {
				Workspace
					.join("Target")
					.join("build-reactor")
					.join("bundle-cache")
			},
		};

		Self {
			Dir,

			Workspace,

			Temp_Grace:std::env::var(
				"LAND_REACTOR_BUNDLE_CACHE_TEMP_GRACE_SECS",
			)
			.ok()
			.and_then(|Value| Value.trim().parse::<u64>().ok())
			.map(Duration::from_secs)
			.unwrap_or_else(|| Duration::from_secs(DEFAULT_TEMP_GRACE_SECS)),

			Max_Records:std::env::var("LAND_REACTOR_BUNDLE_CACHE_MAX_RECORDS")
				.ok()
				.and_then(|Value| Value.trim().parse::<usize>().ok())
				.unwrap_or(DEFAULT_MAX_RECORDS),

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
	/// Runs skipped because the inputs, marker and bundle outputs all matched.
	pub(crate) Hits:u64,

	/// Runs where missing or altered outputs were restored from verified
	/// blobs without running Rest.
	pub(crate) Repairs:u64,

	/// Runs that executed the full stage because the marker was absent or
	/// stale, or an output could not be repaired.
	pub(crate) Misses:u64,

	/// Runs that executed the full stage without caching because the inputs
	/// could not be fingerprinted safely.
	pub(crate) Skips:u64,

	/// Leftover temp files, old records and orphan blobs removed.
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

	/// Record removed temp files, records and blobs.
	fn Pruned(&self, Count:u64) {
		self.Pruned.fetch_add(Count, Ordering::Relaxed);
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

/// Cache decision of one bundle stage run.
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

	fn With_Output(mut self, Output:String) -> Self {
		self.Output_Digest = Some(Output);

		self
	}
}

/// Run the workbench bundle stage with the content-addressed skip cache.
///
/// Enabled by default (set `LAND_REACTOR_BUILD=0` to disable): with a stable
/// fingerprint, skips `Full` when the marker still matches the inputs and the
/// validated bundle outputs; repairs missing or altered outputs from verified
/// blobs and re-validates; otherwise runs `Full` and records the marker and
/// blobs on success. When explicitly disabled, calls `Full` directly and
/// touches no cache file. Cache I/O never fails the stage.
///
/// `Full` runs the unchanged stage (Rest plus manifest validation) and returns
/// the manifest digest; `Validate` re-checks the existing outputs and returns
/// the same digest without running Rest.
pub(crate) fn Fn<E>(
	Root:&Path,

	Request:&Request,

	Out_Dir:&Path,

	Out_Rel:&str,

	Generator:Option<&Path>,

	Env:&HashMap<String, String>,

	Full:impl FnOnce() -> Result<String, E>,

	Validate:impl Fn() -> Result<String, E>,
) -> Result<String, E> {
	let ((Outcome, Decision), Measured) = Hosted::Stage::Measure(|| {
		if !Enabled() {
			let Outcome = Full();

			let Decision = Decision::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Cache_Disabled,
			);

			return (Outcome, Decision);
		}

		let Context = Context::Of(Root);

		Fn_With_Decision(
			&Context, Request, Out_Dir, Out_Rel, Generator, Env, Full, Validate,
		)
	});

	let Detail = match &Outcome {
		Ok(Digest) => {
			let mut Detail = Hosted::Stage::Detail::New(
				Decision.Cache,
				Decision.Why,
			)
			.With_Changed(matches!(
				Decision.Cache,
				Hosted::Stage::Cache_Status::Miss
					| Hosted::Stage::Cache_Status::Repair
			))
			.With_Output(Digest.clone());

			if let Some(Fingerprint) = &Decision.Fingerprint {
				Detail = Detail.With_Input(Fingerprint.clone());
			}

			Detail
		},

		Err(_) => {
			let mut Detail = Hosted::Stage::Detail::New(
				Decision.Cache,
				Decision.Why,
			)
			.With_Success(false);

			if let Some(Fingerprint) = &Decision.Fingerprint {
				Detail = Detail.With_Input(Fingerprint.clone());
			}

			if let Some(Digest) = &Decision.Output_Digest {
				Detail = Detail.With_Output(Digest.clone());
			}

			Detail
		},
	};

	crate::Stage::Record(
		"Maintain.Bundle",
		"Element/Maintain/Configuration/Source/Build/Transaction/Bundle/Cache/Run.rs",
		Measured,
		Detail,
	);

	Outcome
}

/// `Fn` with an explicit context; the testable core without env reads.
pub(crate) fn Fn_With<E>(
	Context:&Context,

	Request:&Request,

	Out_Dir:&Path,

	Out_Rel:&str,

	Generator:Option<&Path>,

	Env:&HashMap<String, String>,

	Full:impl FnOnce() -> Result<String, E>,

	Validate:impl Fn() -> Result<String, E>,
) -> Result<String, E> {
	Fn_With_Decision(
		Context, Request, Out_Dir, Out_Rel, Generator, Env, Full, Validate,
	)
	.0
}

/// `Fn_With` that also returns the cache decision for stage telemetry.
fn Fn_With_Decision<E>(
	Context:&Context,

	Request:&Request,

	Out_Dir:&Path,

	Out_Rel:&str,

	Generator:Option<&Path>,

	Env:&HashMap<String, String>,

	Full:impl FnOnce() -> Result<String, E>,

	Validate:impl Fn() -> Result<String, E>,
) -> (Result<String, E>, Decision) {
	let Some(Fingerprint) = Fingerprint::Fn(Request, Out_Rel, Generator, Env)
	else {
		Context.Counters.Skip();

		Trace(
			"skip: Rest generator binary absent or unreadable; cannot \
			 fingerprint inputs",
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

	// Hold an advisory slot lease for the whole decision, restore or capture so
	// a concurrent collection never evicts the entry under this run.
	let _Lease = Marker::Lease(
		&Context.Dir,
		&Fingerprint,
		Context.Temp_Grace,
		Context.Max_Records,
	);

	let Seen = Marker::Read(&Context.Dir, &Fingerprint);

	if let Some(Seen) = &Seen {
		if let Ok(Digest) = Validate() {
			if Digest == Seen.Manifest {
				Context.Counters.Hit();

				Trace(&format!(
					"hit: bundle manifest and outputs unchanged (key {})",
					Short(&Fingerprint)
				));

				return (
					Ok(Digest),
					Decision::New(
						Hosted::Stage::Cache_Status::Hit,
						Hosted::Stage::Why_Rebuilt::Current,
					)
					.With_Fingerprint(Fingerprint),
				);
			}
		}

		if let Some(Restored) = Outputs::Restore(&Context.Dir, Out_Dir, Seen) {
			if Restored > 0 {
				if let Ok(Digest) = Validate() {
					if Digest == Seen.Manifest {
						let (Recorded, Temps) = Marker::Write(
							&Context.Dir,
							Seen,
							Context.Temp_Grace,
						);

						Context.Counters.Repair();

						Context.Counters.Pruned(Temps);

						if Temps > 0 {
							Trace(&format!("gc: pruned {Temps} temp file(s)"));
						}

						Trace(&format!(
							"repair: restored {Restored} bundle file(s) \
							 from cache (key {})",
							Short(&Fingerprint)
						));

						if !Recorded {
							Trace("repair: marker not recorded");
						}

						return (
							Ok(Digest.clone()),
							Decision::New(
								Hosted::Stage::Cache_Status::Repair,
								Hosted::Stage::Why_Rebuilt::Output_Missing,
							)
							.With_Fingerprint(Fingerprint)
							.With_Output(Digest),
						);
					}
				}
			}
		}
	}

	let Reason = match &Seen {
		None => "no marker",

		Some(_) => "bundle outputs missing or changed",
	};

	let Why = match &Seen {
		None => Hosted::Stage::Why_Rebuilt::Cold,

		Some(_) => Hosted::Stage::Why_Rebuilt::Output_Changed,
	};

	Trace(&format!("miss: {Reason} (key {})", Short(&Fingerprint)));

	let Digest = match Full() {
		Ok(Digest) => Digest,

		Err(Error) => {
			return (
				Err(Error),
				Decision::New(Hosted::Stage::Cache_Status::Miss, Why)
					.With_Fingerprint(Fingerprint),
			);
		},
	};

	match Outputs::Capture(&Context.Dir, Out_Dir, &Fingerprint, &Digest) {
		Some(Recorded) => {
			let (Written, Temps) =
				Marker::Write(&Context.Dir, &Recorded, Context.Temp_Grace);

			let Collected = Marker::Collect(
				&Context.Dir,
				&Fingerprint,
				Context.Max_Records,
				Context.Temp_Grace,
			);

			Context.Counters.Miss();

			Context.Counters.Pruned(Temps + Collected);

			if Temps > 0 {
				Trace(&format!("gc: pruned {Temps} temp file(s)"));
			}

			if Collected > 0 {
				Trace(&format!(
					"gc: collected {Collected} old record/blob file(s)"
				));
			}

			if Written {
				Trace("miss: recorded");
			} else {
				Trace("miss: not recorded");
			}
		},

		None => {
			Context.Counters.Miss();

			Trace("miss: outputs could not be captured");
		},
	}

	(
		Ok(Digest.clone()),
		Decision::New(Hosted::Stage::Cache_Status::Miss, Why)
			.With_Fingerprint(Fingerprint)
			.With_Output(Digest),
	)
}
