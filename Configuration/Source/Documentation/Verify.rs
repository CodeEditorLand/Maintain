//! # Documentation::Verify: whether a tree is current
//!
//! ## What this is
//!
//! Reads every covered tree's `doc/index.html`, asks whether it carries the
//! active rustdoc's version line through the shared `Active::Fn`, and compares
//! `doc/_headers` against the policy in force. A passing check is cached per
//! tree in the shared `Validate::Incremental` / `Hosted::Stage::Cache` outcome
//! cache, keyed by the tree's source/input digest, active rustdoc version,
//! `_headers` policy bytes and the verified output files; unchanged trees reuse
//! the cached pass and changed inputs, outputs, version or policy re-check.
//! `Verify::Full::Fn` runs the same checks without consulting or writing the
//! cache for full/release verification.
//!
//! Each tree emits one `Maintain.Documentation.Verify.<tree>` stage record with
//! its cache outcome (hit/miss/uncached), why-rebuilt reason, input digest and
//! success flag through the shared `Hosted::Stage` telemetry that
//! `Performance::Metrics` aggregates into per-stage hit/miss/why rows and the
//! verified-tree count (`Runs`).
//!
//! ## Why it exists
//!
//! rustdoc stamps its version into every page, and a tree built by one nightly
//! and a tree built by another differ in more than a footer: the search index
//! changes shape. A set of trees that disagree about their renderer is a set
//! that cannot be published together, and nothing else in the tree notices.
//!
//! The policy has the same problem from the other side: it is edited as a file,
//! so an edit leaves every published tree carrying the previous text until the
//! next render. Presence alone would call that current, so the bytes are
//! compared, not the path.
//!
//! ## What it refuses
//!
//! - A build: this reads, so it never invokes cargo and never writes a
//!   documentation tree; the shared stage cache records only passing outcomes.
//! - A parsed version: the active line is matched as a substring, so an
//!   unparseable stamp is stale rather than assumed current.
//! - An absent toolchain: an empty `rustdoc --version` is a refusal, not a
//!   match against every page.
//! - A stale set: one tree built by another renderer, or carrying another
//!   policy, fails the run, so the verb is a gate rather than a report nobody
//!   reads.
//! - A cached failure: only passing checks are recorded; a failed check is
//!   never cached and always re-runs.
//!
//! Implementation detail: `Check::Fn` is the one tree check, `Identity::Fn`
//! owns the cache identity, and `Full::Fn` bypasses the cache.

/// Semantic stage id of cached verification pass outcomes.
pub const Stage: &str = "Maintain.Documentation.Verify";

/// Source owner path recorded on each verify stage record.
pub const Owner: &str =
	"Element/Maintain/Configuration/Source/Documentation/Verify.rs";

pub mod Full;

pub mod Identity;

mod Check;

struct Checked_Tree {
	Cached: bool,

	Result: Result<(), String>,

	Identity: Option<Hosted::Stage::Cache::Identity>,

	Cache: Hosted::Stage::Cache_Status,

	Why: Hosted::Stage::Why_Rebuilt,

	Input_Digest: Option<String>,

	Publish: Option<Publish::Manifest::Struct>,

	Publish_Cache: Hosted::Stage::Cache_Status,

	Publish_Why: Hosted::Stage::Why_Rebuilt,

	Publish_Changed: bool,
}

fn Verify_Content(
	LandRoot: &Path,
	Target: &DocumentationScope,
	Active: &str,
	Wanted: &str,
	Cache: bool,
) -> (
	Result<(), String>,
	Option<Publish::Manifest::Struct>,
	Hosted::Stage::Cache_Status,
	Hosted::Stage::Why_Rebuilt,
	bool,
) {
	let Check_Result = Check::Fn(Target, Active, Wanted);

	if let Err(Cause) = Check_Result {
		let (Cache, Why) = match Cache {
			true => {
				(
					Hosted::Stage::Cache_Status::Miss,
					Hosted::Stage::Why_Rebuilt::Output_Changed,
				)
			},

			false => {
				(
					Hosted::Stage::Cache_Status::Uncached,
					Hosted::Stage::Why_Rebuilt::Always_Run,
				)
			},
		};

		return (Err(Cause), None, Cache, Why, false);
	}

	let Expected = Publish::Cache::Expected(LandRoot, &Target.Name);

	match Publish::Verify::Fn(LandRoot, Target, Expected.as_ref()) {
		Ok(Manifest) => {
			let (Publish_Cache, Publish_Why, Changed) = match Cache {
				false => {
					(
						Hosted::Stage::Cache_Status::Uncached,
						Hosted::Stage::Why_Rebuilt::Always_Run,
						false,
					)
				},

				true => {
					match Expected.is_some() {
						true => {
							(
								Hosted::Stage::Cache_Status::Hit,
								Hosted::Stage::Why_Rebuilt::Current,
								false,
							)
						},

						false => {
							(
								Hosted::Stage::Cache_Status::Miss,
								Hosted::Stage::Why_Rebuilt::Cold,
								true,
							)
						},
					}
				},
			};

			(
				Ok(()),
				match Cache {
					true => Some(Manifest),

					false => None,
				},
				Publish_Cache,
				Publish_Why,
				Changed,
			)
		},

		Err(Cause) => {
			let (Publish_Cache, Publish_Why) = match Cache {
				false => {
					(
						Hosted::Stage::Cache_Status::Uncached,
						Hosted::Stage::Why_Rebuilt::Always_Run,
					)
				},

				true => {
					match Expected.is_some() {
						true => {
							(
								Hosted::Stage::Cache_Status::Miss,
								Hosted::Stage::Why_Rebuilt::Output_Changed,
							)
						},

						false => {
							(
								Hosted::Stage::Cache_Status::Miss,
								Hosted::Stage::Why_Rebuilt::Cold,
							)
						},
					}
				},
			};

			(Err(Cause), None, Publish_Cache, Publish_Why, false)
		},
	}
}

fn Check_Tree(
	LandRoot: &Path,
	Target: &DocumentationScope,
	Active: &str,
	Wanted: &str,
	Cache: bool,
) -> (Checked_Tree, Hosted::Stage::Measured) {
	Hosted::Stage::Measure(|| {
		let Identity = match Cache {
			true => Identity::Fn(LandRoot, Target, Active, Wanted).ok(),

			false => None,
		};

		if let Some(Each) = &Identity {
			let Probe = Incremental::Probe(LandRoot, Each, Stage, &Target.Name);

			if Probe.Is_Hit() {
				return Checked_Tree {
					Cached: true,

					Result: Ok(()),

					Identity: None,

					Cache: Hosted::Stage::Cache_Status::Hit,

					Why: Hosted::Stage::Why_Rebuilt::Current,

					Input_Digest: Some(Each.Input_Digest.clone()),

					Publish: None,

					Publish_Cache: Hosted::Stage::Cache_Status::Hit,

					Publish_Why: Hosted::Stage::Why_Rebuilt::Current,

					Publish_Changed: false,
				};
			}

			let (Result, Publish, Publish_Cache, Publish_Why, Publish_Changed) =
				Verify_Content(LandRoot, Target, Active, Wanted, Cache);

			let Identity = match &Result {
				Ok(()) => Some(Each.clone()),

				_ => None,
			};

			return Checked_Tree {
				Cached: false,

				Result,

				Identity,

				Publish,

				Publish_Cache,

				Publish_Why,

				Publish_Changed,

				Cache: Probe.Cache(),

				Why: Probe.Why(),

				Input_Digest: Some(Each.Input_Digest.clone()),
			};
		}

		let (Result, Publish, Publish_Cache, Publish_Why, Publish_Changed) =
			Verify_Content(LandRoot, Target, Active, Wanted, Cache);

		Checked_Tree {
			Cached: false,

			Result,

			Identity: None,

			Publish,

			Publish_Cache,

			Publish_Why,

			Publish_Changed,

			Cache: Hosted::Stage::Cache_Status::Uncached,

			Why: match Cache {
				true => Hosted::Stage::Why_Rebuilt::Uncacheable,

				false => Hosted::Stage::Why_Rebuilt::Always_Run,
			},

			Input_Digest: None,
		}
	})
}

fn Run(
	LandRoot: &Path,
	Targets: &[DocumentationScope],
	Cache: bool,
) -> ErrorResultType<()> {
	let Active = ::DocumentationCore::Active::Fn()?;

	let Wanted = match Policy::Fn(LandRoot) {
		Ok(Wanted) => Wanted,

		Err(Cause) => return Err(RuntimeErrorEnum::Refused(Cause)),
	};

	Report::Line(
		Word::Note,
		&["documentation", &format!("{} trees", Targets.len()), &Active],
	);

	let mut Current = 0usize;

	let mut Stale = 0usize;

	let mut Cached = 0usize;

	// Every tree is independent; identity digests, cache probes and checks run
	// on the pool and are reported in plan order. Passing outcomes are recorded
	// and stage telemetry is emitted on the main thread in plan order. The
	// full/release bypass scope is thread-local and rayon workers do not
	// inherit it, so capture it before dispatch and re-enter it on each worker.
	let Bypass = Incremental::Bypass_Active();

	let Checked = ::Runtime::Pool::Ordered::Fn::Fn(
		Targets,
		|Target: &DocumentationScope| {
			let _Bypass = Incremental::Bypass_Scope::Inherit(Bypass);

			Ok::<
				(Checked_Tree, Hosted::Stage::Measured),
				::Generator::Runtime::Error::RuntimeErrorEnum,
			>(Check_Tree(LandRoot, Target, &Active, &Wanted, Cache))
		},
	)?;

	for (Target, (Each, Measured)) in Targets.iter().zip(Checked) {
		let Success = Each.Result.is_ok();

		let Stage_Name = format!("{}.{}", Stage, Target.Name);

		let mut Detail = Hosted::Stage::Detail::New(Each.Cache, Each.Why)
			.With_Changed(false)
			.With_Success(Success);

		if let Some(Digest) = &Each.Input_Digest {
			Detail = Detail.With_Input(Digest.as_str());
		}

		if let Some(Manifest) = &Each.Publish {
			Detail = Detail.With_Output(Manifest.Cache_Key.as_str());
		}

		let _ =
			::Generator::Stage::Record(&Stage_Name, Owner, Measured, Detail);

		let Publish_Stage_Name =
			format!("Maintain.Documentation.Publish.{}", Target.Name);

		let Publish_Owner = "Element/Maintain/Configuration/Source/Documentation/Publish/Verify.rs";

		let mut Publish_Detail =
			Hosted::Stage::Detail::New(Each.Publish_Cache, Each.Publish_Why)
				.With_Changed(Each.Publish_Changed)
				.With_Success(Success);

		if let Some(Manifest) = &Each.Publish {
			Publish_Detail =
				Publish_Detail.With_Output(Manifest.Cache_Key.as_str());
		}

		let _ = ::Generator::Stage::Record(
			&Publish_Stage_Name,
			Publish_Owner,
			Measured,
			Publish_Detail,
		);

		match Each.Result {
			Ok(()) => {
				if let Some(Identity) = &Each.Identity {
					let _ = Incremental::Record(
						LandRoot,
						Identity,
						Stage,
						&Target.Name,
					);
				}

				if Each.Publish_Changed {
					if let Some(Manifest) = Each.Publish {
						let _ = Publish::Cache::Record(LandRoot, &Manifest);
					}
				}

				Report::Detail(
					Word::Pass,
					&[
						&Target.Name,
						"current",
						Each.Cache.As_Str(),
						Each.Why.As_Str(),
					],
				);

				if Each.Cached {
					Cached += 1;
				}

				Current += 1;
			},

			Err(Cause) => {
				Report::Warn(&Target.Name, Word::Fail, &Cause);

				Stale += 1;
			},
		}
	}

	let Verified = Current + Stale;

	let VerifiedText = format!("{} verified", Verified);

	let CachedText = format!("{} cached", Cached);

	Report::Detail(
		Word::Note,
		&["documentation", VerifiedText.as_str(), CachedText.as_str()],
	);

	let CurrentText = Current.to_string();

	let StaleText = Stale.to_string();

	Report::Detail(Word::Done, &[&CurrentText, "current", &StaleText, "stale"]);

	match Stale {
		0 => Ok(()),

		Count => {
			Err(RuntimeErrorEnum::Refused(format!(
				"documentation: {} trees are not current",
				Count
			)))
		},
	}
}

/// Report, per tree, whether it was built by the active rustdoc, reusing
/// cached passing outcomes for unchanged trees.
pub fn Fn(
	LandRoot: &Path,
	Targets: &[DocumentationScope],
) -> ErrorResultType<()> {
	Run(LandRoot, Targets, true)
}

use std::path::Path;

use Evidential::Record::Word::Enum::RecordWord as Word;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Report;
use ::DocumentationCore::{Policy, Scope::DocumentationScope};

use crate::{Documentation::Publish, Validate::Incremental};
