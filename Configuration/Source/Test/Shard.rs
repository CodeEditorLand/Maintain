//! # Test::Shard: bounded parallel per-shard execution of selected test suites
//!
//! ## Contract
//!
//! - `Suite_Shards(&Suite) -> Vec<String>`: the knowledge shards one selected
//!   test suite maps to through `Validate::Shard::Of_Test_Path` (the suite
//!   package when the path is empty).
//! - `Groups(Plan) -> Vec<(String, Vec<Suite>)>`: partitions the suites of one
//!   `Test::Impact::Plan` by the `Store::Shard` knowledge shard each suite path
//!   maps to through `Validate::Shard::Of_Test_Path` (the suite package when
//!   the path is empty); group order follows `Store::Shard::All` and the
//!   unsharded group (`""`) is last, preserving suite order inside each group.
//! - `Lanes(Plan, Bound) -> Vec<(String, Vec<Suite>)>`: bounded execution
//!   partitions over `Groups`: non-empty shard groups stay one sequential
//!   partition, while the unsharded group splits its independent vitest and
//!   TypeScript suites round-robin across at most `Bound` lanes (`lane:<n>`)
//!   and keeps unsharded Rust suites in one sequential partition; `Bound <= 1`
//!   returns `Groups(Plan)`. `Run` uses `Lanes(Plan, Workers())` and folds
//!   results in canonical plan index order regardless of lane completion order.
//! - `Resolve(Resources, Override) -> usize` / `Workers() -> usize`: the
//!   memory-aware worker bound for concurrent shard partitions through
//!   `Hosted::Execution::Worker::Resolve` with the `Cargo` workload estimate,
//!   the measured available-memory snapshot and the `MAINTAIN_WORKERS`
//!   override, always at least one.
//! - `Run(Root, Plan, Check, DryRun) -> Result<Summary, String>`: pre-probes
//!   every selected suite's cached pass outcome in canonical plan order
//!   (`Mode::Selected`, non-negative-control, non-dry-run), prints the
//!   `cached`/`uncached` lines, and schedules only the remaining affected
//!   suites: shard groups run in bounded lanes of the shared Maintain blocking
//!   pool (`::Runtime::Pool::Blocking::Within::Fn` sized by `Workers`; no
//!   second pool and no unbounded fan-out), suites inside one shard run
//!   sequentially and stop at that shard's first failure, passing outcomes are
//!   recorded in canonical plan order on the main thread (single-writer cache),
//!   and the summary and first failure are folded in canonical shard/suite
//!   order regardless of completion order.
//! - Cache semantics are `Test::Impact`'s: a `Mode::Selected` suite that is not
//!   a negative control and not a dry run probes `Impact::Identity` through the
//!   shared `Validate::Incremental` stage cache, a hit skips the body, a pass
//!   records the outcome and a failure is never recorded. Negative controls
//!   always run uncached; `Full`/`Release` never cache.
//! - Single-group plans, unchanged plans and dry runs delegate to
//!   `Test::Impact::Run` unchanged, so the sequential path and exact command
//!   printing are kept. Compiled test binaries are reused through Cargo's one
//!   shared target directory and target-selected `--lib`/`--test` runs (no
//!   second test-binary cache); suites sharing a shard run sequentially so a
//!   second filter invocation reuses the binary the first compiled.
//! - `MUST NOT` weaken a suite: every suite runs through `Impact::Execute` (the
//!   existing `Test::Run` owners); selection, identity and recording are reused
//!   from `Test::Impact`/`Validate::Incremental`.
//!
//! ## Limits
//!
//! - Mechanism-only exception: `Test::Shard` owns bounded lane partitioning and
//!   the `Cached` ContainerCount measurement, not a parallel row type; selected
//!   suites, plans and summaries are the canonical `Test::Impact` Container
//!   rows (`TestImpactSuite`/`TestImpactPlan`/`TestImpactSummary`) and
//!   `Summary::Measure`.
//! - Child process output from concurrent shard groups can interleave on the
//!   terminal; this module's own status lines are printed in canonical order.
//! - A failure in one shard does not cancel another shard already running in
//!   the same bounded pass; the first failure in canonical group order is the
//!   one reported after every lane settles.

/// The knowledge shards one selected test suite maps to.
pub fn Suite_Shards(Suite: &Impact::Suite) -> Vec<String> {
	let Path = match Suite.Path.is_empty() {
		true => Suite.Package.as_str(),

		false => Suite.Path.as_str(),
	};

	Validate::Shard::Of_Test_Path(Path)
}

/// Partition a test plan's suites into deterministic shard groups.
pub fn Groups(Plan: &Impact::Plan) -> Vec<(String, Vec<Impact::Suite>)> {
	let mut By_Name: BBTreeMap<String, Impact::Suite> = BBTreeMap::new();

	let mut Names: Vec<String> = Vec::new();

	for Suite in &Plan.Suites {
		if !By_Name.contains_key(&Suite.Name) {
			Names.push(Suite.Name.clone());
		}

		By_Name.insert(Suite.Name.clone(), Suite.clone());
	}

	Validate::Shard::Group(&Names, |Name| {
		By_Name.get(Name).map(Suite_Shards).unwrap_or_default()
	})
	.into_iter()
	.map(|(Shard, Names)| {
		let Suites = Names
			.into_iter()
			.filter_map(|Name| By_Name.get(&Name).cloned())
			.collect();

		(Shard, Suites)
	})
	.collect()
}

/// Partition a test plan's shard groups into bounded execution lanes.
///
/// Non-empty shard groups stay one sequential partition (suites sharing a
/// knowledge shard run sequentially so a compiled binary is reused); the
/// unsharded group splits its independent vitest and TypeScript suites across
/// at most `Bound` lanes round-robin in suite order, while unsharded Rust
/// suites stay one sequential partition. `Bound <= 1` returns `Groups(Plan)`.
pub fn Lanes(
	Plan: &Impact::Plan,

	Bound: usize,
) -> Vec<(String, Vec<Impact::Suite>)> {
	let Groups = Groups(Plan);

	if Bound <= 1 {
		return Groups;
	}

	let mut Out: Vec<(String, Vec<Impact::Suite>)> = Vec::new();

	for (Shard, Members) in Groups {
		if !Shard.is_empty() {
			Out.push((Shard, Members));

			continue;
		}

		let mut Sequential: Vec<Impact::Suite> = Vec::new();

		let mut Independent: Vec<Impact::Suite> = Vec::new();

		for Suite in Members {
			match Suite.Kind {
				Impact::Kind::Rust => Sequential.push(Suite),

				Impact::Kind::Vitest | Impact::Kind::TypeScript => {
					Independent.push(Suite)
				},
			}
		}

		if Independent.is_empty() {
			if !Sequential.is_empty() {
				Out.push((String::new(), Sequential));
			}

			continue;
		}

		let Lane_Count = match Sequential.is_empty() {
			true => Bound,

			false => Bound.saturating_sub(1).max(1),
		};

		let Lane_Count = Lane_Count.min(Independent.len()).max(1);

		let mut Split: Vec<Vec<Impact::Suite>> = vec![Vec::new(); Lane_Count];

		for (Position, Suite) in Independent.into_iter().enumerate() {
			Split[Position % Lane_Count].push(Suite);
		}

		if !Sequential.is_empty() {
			Out.push((String::new(), Sequential));
		}

		for (Index, Members) in Split.into_iter().enumerate() {
			if !Members.is_empty() {
				Out.push((format!("lane:{}", Index + 1), Members));
			}
		}
	}

	Out
}

/// The memory-aware worker bound for concurrent shard partitions.
pub fn Resolve(
	Resources: Hosted::Execution::Worker::Resources,

	Override: Option<u64>,
) -> usize {
	Hosted::Execution::Worker::Resolve(
		Hosted::Execution::Worker::Workload::Cargo,
		Resources,
		Override,
	)
	.max(1)
}

/// The memory-aware worker bound for the current host.
pub fn Workers() -> usize {
	Hosted::Execution::Worker::Resolve_Environment(
		Hosted::Execution::Worker::Workload::Cargo,
		Hosted::Environment::Typed::ReadMaintainWorkers(),
	)
	.max(1)
}

/// Run one selected test plan with bounded parallel per-shard lanes.
///
/// # Errors
///
/// Returns the first failing suite's runner error in canonical shard/suite
/// order; failed suites are never recorded and always re-run.
pub fn Run(
	Root: &Path,

	Plan: &Impact::Plan,

	Check: bool,

	DryRun: bool,
) -> Result<Impact::Summary, String> {
	if Plan.Mode == Impact::Mode::Unchanged {
		return Impact::Run(Root, Plan, Check, DryRun);
	}

	let Partitions = Lanes(Plan, Workers());

	if Partitions.len() <= 1 || DryRun {
		return Impact::Run(Root, Plan, Check, DryRun);
	}

	let _ = super::Cache::Maintain(Root, Plan, DryRun);

	let mut Identities: Vec<Option<Hosted::Stage::Cache::Identity>> =
		vec![None; Plan.Suites.len()];

	let mut States: Vec<(
		Hosted::Stage::Cache_Status,
		Hosted::Stage::Why_Rebuilt,
	)> = vec![
		(
			Hosted::Stage::Cache_Status::Uncached,
			Hosted::Stage::Why_Rebuilt::Always_Run,
		);
		Plan.Suites.len()
	];

	let mut Scheduled: Vec<bool> = vec![false; Plan.Suites.len()];

	let mut Pre_Lines: Vec<String> = Vec::new();

	let mut Cached = Common::Notice::ContainerCount::Zero();

	for (Index, Suite) in Plan.Suites.iter().enumerate() {
		let Cacheable = Plan.Mode == Impact::Mode::Selected
			&& !Suite.Negative_Controls
			&& !DryRun;

		if Cacheable {
			match Impact::Identity(Root, Suite, Check) {
				Ok(Each) => {
					let (Decision, Measured) = Hosted::Stage::Measure(|| {
						Incremental::Probe(
							Root,
							&Each,
							Impact::Stage,
							&Suite.Name,
						)
					});

					if Decision.Is_Hit() {
						let Output = Impact::Pass_Digest(&Suite.Name);

						Impact::Record_Telemetry(
							"Maintain.Test",
							"Element/Maintain/Configuration/Source/Test/Shard.rs",
							Hosted::Stage::Cache_Status::Hit,
							Hosted::Stage::Why_Rebuilt::Current,
							Measured,
							true,
							false,
							Some(Each.Input_Digest.as_str()),
							Some(Output.as_str()),
						);

						Pre_Lines.push(format!("  cached\t{}", Suite.Name));

						Cached += Common::Notice::ContainerCount::One();

						continue;
					}

					States[Index] = (Decision.Cache(), Decision.Why());

					Identities[Index] = Some(Each);
				},

				Err(Why) => {
					Pre_Lines
						.push(format!("  uncached\t{}\t{Why}", Suite.Name));
				},
			}
		}

		Scheduled[Index] = true;
	}

	let mut Index_By_Name: BBTreeMap<String, usize> = BBTreeMap::new();

	for (Index, Suite) in Plan.Suites.iter().enumerate() {
		Index_By_Name.insert(Suite.Name.clone(), Index);
	}

	let mut Partitioned: Vec<Vec<(usize, Impact::Suite)>> = Vec::new();

	for (_, Members) in &Partitions {
		let mut Items: Vec<(usize, Impact::Suite)> = Vec::new();

		for Suite in Members {
			if let Some(Index) = Index_By_Name.get(&Suite.Name) {
				if Scheduled[*Index] {
					Items.push((*Index, Suite.clone()));
				}
			}
		}

		if !Items.is_empty() {
			Partitioned.push(Items);
		}
	}

	println!(
		"test-impact\tmode={}\tsuites={}\tshards={}",
		Plan.Mode.Label(),
		Plan.Suites.len(),
		Partitioned.len()
	);

	for Line in &Pre_Lines {
		println!("{Line}");
	}

	let mut Done: Vec<Option<(Result<(), String>, Hosted::Stage::Measured)>> =
		vec![None; Plan.Suites.len()];

	if Partitioned.len() <= 1 {
		if let Some(Items) = Partitioned.into_iter().next() {
			for (Index, Suite) in Items {
				let (Outcome, Measured) = Hosted::Stage::Measure(|| {
					Impact::Execute(Root, &Suite, Check, DryRun)
				});

				let Failed = Outcome.is_err();

				Done[Index] = Some((Outcome, Measured));

				if Failed {
					break;
				}
			}
		}
	} else {
		let Root_Owned = Root.to_path_buf();

		let Settled = ::Runtime::Pool::Blocking::Within::Fn(
			Partitioned,
			Arc::new(
				move |Items: &Vec<(usize, Impact::Suite)>| -> ErrorResultType<
					Vec<(usize, Result<(), String>, Hosted::Stage::Measured)>,
				> {
					let mut Results: Vec<(
						usize,
						Result<(), String>,
						Hosted::Stage::Measured,
					)> = Vec::new();

					for (Index, Suite) in Items {
						let (Outcome, Measured) =
							Hosted::Stage::Measure(|| {
								Impact::Execute(
									&Root_Owned,
									Suite,
									Check,
									DryRun,
								)
							});

						let Failed = Outcome.is_err();

						Results.push((*Index, Outcome, Measured));

						if Failed {
							break;
						}
					}

					Ok(Results)
				},
			),
			Workers(),
		)
		.map_err(|Why| Why.to_string())?;

		for Partition in Settled {
			for (Index, Outcome, Measured) in Partition {
				Done[Index] = Some((Outcome, Measured));
			}
		}
	}

	let mut Total = Impact::Summary {
		Selected: Plan.Suites.len(),

		Cached: Cached.Value() as usize,

		..Impact::Summary::default()
	};

	let mut First_Failure: Option<String> = None;

	for (Index, Suite) in Plan.Suites.iter().enumerate() {
		if !Scheduled[Index] {
			continue;
		}

		let (Cache, Why_State) = States[Index];

		let Input_Digest =
			Identities[Index].as_ref().map(|Each| Each.Input_Digest.clone());

		match &Done[Index] {
			Some((Ok(()), Measured)) => {
				Total.Passed += 1;

				let Recorded = match Identities[Index].as_ref() {
					Some(Each) => {
						let Written = Incremental::Record(
							Root,
							Each,
							Impact::Stage,
							&Suite.Name,
						);

						if !Written {
							println!("  record-failed\t{}", Suite.Name);
						}

						Written
					},

					None => false,
				};

				let Output = Impact::Pass_Digest(&Suite.Name);

				Impact::Record_Telemetry(
					"Maintain.Test",
					"Element/Maintain/Configuration/Source/Test/Shard.rs",
					Cache,
					Why_State,
					*Measured,
					true,
					Recorded,
					Input_Digest.as_deref(),
					Some(Output.as_str()),
				);
			},

			Some((Err(Why), Measured)) => {
				Total.Failed += 1;

				Impact::Record_Telemetry(
					"Maintain.Test",
					"Element/Maintain/Configuration/Source/Test/Shard.rs",
					Cache,
					Why_State,
					*Measured,
					false,
					false,
					Input_Digest.as_deref(),
					None,
				);

				if First_Failure.is_none() {
					First_Failure = Some(Why.clone());
				}
			},

			None => {},
		}
	}

	match First_Failure {
		Some(Why) => Err(Why),

		None => Ok(Total),
	}
}

#[cfg(test)]
mod Tests {
	use Hosted::Execution::Worker::Resources;

	use super::{Groups, Resolve};
	use crate::Test::Impact::{Kind, Mode, Plan, Suite};

	fn Suite_Of(Name: &str, Path: &str) -> Suite {
		Suite {
			Kind: Kind::Rust,

			Name: Name.to_string(),

			Path: Path.to_string(),

			Package: "Element/Maintain".to_string(),

			Package_Name: "Maintain".to_string(),

			Target: "Test".to_string(),

			Filters: Vec::new(),

			Negative_Controls: false,

			Reasons: Vec::new(),
		}
	}

	fn Plan_Of(Suites: Vec<Suite>) -> Plan {
		Plan {
			Mode: Mode::Selected,

			Changed: Vec::new(),

			Unmapped: Vec::new(),

			Suites,

			Notes: Vec::new(),

			Impact: Default::default(),
		}
	}

	#[test]
	fn Groups_Preserve_Canonical_Shard_And_Suite_Order() {
		let Plan = Plan_Of(vec![
			Suite_Of("a", "Element/Maintain/Test/Validate.rs"),
			Suite_Of(
				"b",
				"Element/Maintain/Configuration/Source/Test/Shard.rs",
			),
			Suite_Of("c", "Element/Maintain/Test/Validate.rs"),
		]);

		let First = Groups(&Plan);

		let Second = Groups(&Plan);

		assert_eq!(First, Second);

		let Flat: Vec<String> = First
			.iter()
			.flat_map(|(_, Suites)| Suites.iter().map(|Each| Each.Name.clone()))
			.collect();

		let mut Sorted = Flat.clone();

		Sorted.sort();

		assert_eq!(
			Sorted,
			vec!["a".to_string(), "b".to_string(), "c".to_string()]
		);

		let Pos_A = Flat.iter().position(|Each| Each == "a").expect("a");

		let Pos_C = Flat.iter().position(|Each| Each == "c").expect("c");

		assert!(Pos_A < Pos_C);
	}

	#[test]
	fn Resolve_Bounds_Concurrent_Partitions_By_Measured_Memory() {
		let Two_Gib = Resources {
			Parallelism: 16,

			Available_Memory_Bytes: Some(2 * 1024 * 1024 * 1024),
		};

		assert_eq!(Resolve(Two_Gib, None), 1);

		let Eight_Gib = Resources {
			Parallelism: 16,

			Available_Memory_Bytes: Some(8 * 1024 * 1024 * 1024),
		};

		assert_eq!(Resolve(Eight_Gib, None), 4);

		assert_eq!(Resolve(Eight_Gib, Some(2)), 2);

		let Unknown =
			Resources { Parallelism: 8, Available_Memory_Bytes: None };

		assert_eq!(Resolve(Unknown, None), 8);
	}
}

use std::{path::Path, sync::Arc};

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{Test::Impact, Validate, Validate::Incremental};
