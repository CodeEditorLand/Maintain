//! # Performance::Metrics::Build: aggregate one sample into the unified metrics report
//!
//! ## Contract
//!
//! - `Fn(&Sample::Input::Struct) -> Report::Row::Struct`: the one aggregation producing per-`(Stage, Owner)` rows, why histograms, shared cache/fact/scan/execution/verification/pipeline/fan-out rows; `Stage_Accumulator` is its private accumulator.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared contract.

#[derive(Default)]
struct Stage_Accumulator {
	Runs: u64,

	Counts: Stage_Cache_Counts,

	Changed: u64,

	Wall_Millis: u64,

	Wall_Millis_Max: u64,

	CPU_Millis: u64,

	Peak_Memory_Max: u64,

	Hit_Wall_Millis: u64,

	Rebuild_Wall_Millis: u64,

	Why: BBTreeMap<String, u64>,
}

/// Aggregate one sample into the unified metrics report.
pub fn Fn(Sample: &Sample) -> Report {
	let mut By_Stage: BBTreeMap<(String, String), Stage_Accumulator> =
		BBTreeMap::new();

	for Record in &Sample.Stages {
		let Entry = By_Stage
			.entry((Record.Stage.clone(), Record.Owner.clone()))
			.or_default();

		Entry.Runs += 1;

		Entry.Counts.Observe(Record.Cache);

		if !Record.Success {
			Entry.Counts.Failed += ContainerCount::One();
		}

		if Record.Changed {
			Entry.Changed += 1;
		}

		Entry.Wall_Millis += Record.Wall_Millis;

		Entry.Wall_Millis_Max = Entry.Wall_Millis_Max.max(Record.Wall_Millis);

		Entry.CPU_Millis += Record.CPU_Millis.unwrap_or(0);

		Entry.Peak_Memory_Max =
			Entry.Peak_Memory_Max.max(Record.Peak_Memory_Bytes.unwrap_or(0));

		match Record.Cache {
			Hosted::Stage::Cache_Status::Hit => {
				Entry.Hit_Wall_Millis += Record.Wall_Millis;
			},

			_ => Entry.Rebuild_Wall_Millis += Record.Wall_Millis,
		}

		*Entry
			.Why
			.entry(Record.Why_Rebuilt.As_Str().to_string())
			.or_insert(0) += 1;
	}

	let mut Stages: Vec<Stage_Row> = Vec::new();

	let mut Stage_Set: BBTreeSet<String> = BBTreeSet::new();

	let mut Owner_Set: BBTreeSet<String> = BBTreeSet::new();

	let mut Runs = 0u64;

	let mut Failed = 0u64;

	for ((Stage, Owner), Each) in &By_Stage {
		Stage_Set.insert(Stage.clone());

		Owner_Set.insert(Owner.clone());

		Runs += Each.Runs;

		Failed += Each.Counts.Failed.Value();

		let Why: Vec<Why_Row> = Each
			.Why
			.iter()
			.map(|(Reason, Count)| {
				Why_Row { Reason: Reason.clone(), Count: *Count }
			})
			.collect();

		Stages.push(Stage_Row {
			Stage: Stage.clone(),

			Owner: Owner.clone(),

			Runs: Each.Runs,

			Hits: Each.Counts.Hits.Value(),

			Repairs: Each.Counts.Repairs.Value(),

			Misses: Each.Counts.Misses.Value(),

			Skips: Each.Counts.Skips.Value(),

			Uncached: Each.Counts.Uncached.Value(),

			Failed: Each.Counts.Failed.Value(),

			Changed: Each.Changed,

			Wall_Millis: Each.Wall_Millis,

			Wall_Millis_Max: Each.Wall_Millis_Max,

			CPU_Millis: Each.CPU_Millis,

			Peak_Memory_Max: Each.Peak_Memory_Max,

			Hit_Wall_Millis: Each.Hit_Wall_Millis,

			Rebuild_Wall_Millis: Each.Rebuild_Wall_Millis,

			Why,
		});
	}

	Stages.sort_by(|Left, Right| {
		(&Left.Stage, &Left.Owner).cmp(&(&Right.Stage, &Right.Owner))
	});

	let Outcome_Runs: u64 = Stages
		.iter()
		.filter(|Each| {
			Each.Stage.starts_with("Maintain.Gate")
				|| Each.Stage.starts_with("Maintain.Validate")
				|| Each.Stage.starts_with("Maintain.Test")
		})
		.map(|Each| Each.Runs)
		.sum();

	let Outcome_Hits: u64 = Stages
		.iter()
		.filter(|Each| {
			Each.Stage.starts_with("Maintain.Gate")
				|| Each.Stage.starts_with("Maintain.Validate")
				|| Each.Stage.starts_with("Maintain.Test")
		})
		.map(|Each| Each.Hits)
		.sum();

	let Selection = Sample.Selection.as_ref().map(|Each| {
		Selection_Row {
			Selection: Each.clone(),

			Outcome_Runs,

			Outcome_Hits,

			Outcome_Executed: Outcome_Runs.saturating_sub(Outcome_Hits),
		}
	});

	let Test_Rows: Vec<&Stage_Row> = Stages
		.iter()
		.filter(|Each| {
			Each.Stage == "Maintain.Test"
				&& !Each.Owner.ends_with("/Scenario/Source/Cache.rs")
		})
		.collect();

	let Scenario_Rows: Vec<&Stage_Row> = Stages
		.iter()
		.filter(|Each| {
			Each.Stage == "Maintain.Test"
				&& Each.Owner.ends_with("/Scenario/Source/Cache.rs")
		})
		.collect();

	let Shard_Rows: Vec<&Stage_Row> = Test_Rows
		.iter()
		.copied()
		.filter(|Each| Each.Owner.ends_with("/Test/Shard.rs"))
		.collect();

	let Test_Runs: u64 = Test_Rows.iter().map(|Each| Each.Runs).sum();

	let Test_Hits: u64 = Test_Rows.iter().map(|Each| Each.Hits).sum();

	let Test_Misses: u64 = Test_Rows.iter().map(|Each| Each.Misses).sum();

	let Test_Skips: u64 = Test_Rows.iter().map(|Each| Each.Skips).sum();

	let Test_Uncached: u64 = Test_Rows.iter().map(|Each| Each.Uncached).sum();

	let Test_Failed: u64 = Test_Rows.iter().map(|Each| Each.Failed).sum();

	let Test_Changed: u64 = Test_Rows.iter().map(|Each| Each.Changed).sum();

	let Test_Wall_Millis: u64 =
		Test_Rows.iter().map(|Each| Each.Wall_Millis).sum();

	let Test_Hit_Wall_Millis: u64 =
		Test_Rows.iter().map(|Each| Each.Hit_Wall_Millis).sum();

	let Test_Rebuild_Wall_Millis: u64 =
		Test_Rows.iter().map(|Each| Each.Rebuild_Wall_Millis).sum();

	let mut Test_Why_Map: BBTreeMap<String, u64> = BBTreeMap::new();

	for Row in &Test_Rows {
		for Why in &Row.Why {
			*Test_Why_Map.entry(Why.Reason.clone()).or_insert(0) += Why.Count;
		}
	}

	let Test_Why: Vec<Why_Row> = Test_Why_Map
		.iter()
		.map(|(Reason, Count)| {
			Why_Row { Reason: Reason.clone(), Count: *Count }
		})
		.collect();

	let Shard_Runs: u64 = Shard_Rows.iter().map(|Each| Each.Runs).sum();

	let Shard_Failed: u64 = Shard_Rows.iter().map(|Each| Each.Failed).sum();

	let Shard_Wall_Millis: u64 =
		Shard_Rows.iter().map(|Each| Each.Wall_Millis).sum();

	let Scenario_Runs: u64 = Scenario_Rows.iter().map(|Each| Each.Runs).sum();

	let Scenario_Hits: u64 = Scenario_Rows.iter().map(|Each| Each.Hits).sum();

	let Scenario_Misses: u64 =
		Scenario_Rows.iter().map(|Each| Each.Misses).sum();

	let Scenario_Uncached: u64 =
		Scenario_Rows.iter().map(|Each| Each.Uncached).sum();

	let Scenario_Failed: u64 =
		Scenario_Rows.iter().map(|Each| Each.Failed).sum();

	let Scenario_Wall_Millis: u64 =
		Scenario_Rows.iter().map(|Each| Each.Wall_Millis).sum();

	let Scenario_Rebuild_Wall_Millis: u64 =
		Scenario_Rows.iter().map(|Each| Each.Rebuild_Wall_Millis).sum();

	let Outcomes_Total = Sample.Outcomes.len() as u64;

	let Outcomes_Validate = Sample
		.Outcomes
		.iter()
		.filter(|Each| Each.Stage.starts_with("Maintain.Validate"))
		.count() as u64;

	let Outcomes_Gate = Sample
		.Outcomes
		.iter()
		.filter(|Each| Each.Stage.starts_with("Maintain.Gate"))
		.count() as u64;

	let Outcomes_Test = Sample
		.Outcomes
		.iter()
		.filter(|Each| {
			Each.Stage.starts_with("Maintain.Test")
				&& !Each.Name.starts_with("scenario:")
		})
		.count() as u64;

	let Outcomes_Scenario = Sample
		.Outcomes
		.iter()
		.filter(|Each| {
			Each.Stage.starts_with("Maintain.Test")
				&& Each.Name.starts_with("scenario:")
		})
		.count() as u64;

	let Outcomes_Other = Outcomes_Total.saturating_sub(
		Outcomes_Validate + Outcomes_Gate + Outcomes_Test + Outcomes_Scenario,
	);

	let mut Outcomes_Hits = 0u64;

	let mut Outcomes_Misses = 0u64;

	let mut Outcomes_Repairs = 0u64;

	let mut Outcomes_Skips = 0u64;

	let mut Outcomes_Uncached = 0u64;

	let mut Outcomes_Passed = 0u64;

	let mut Outcomes_Failed = 0u64;

	let mut Outcome_By_Stage: BBTreeMap<String, (u64, u64, u64, u64)> =
		BBTreeMap::new();

	for Row in &Sample.Outcomes {
		let Entry =
			Outcome_By_Stage.entry(Row.Stage.clone()).or_insert((0, 0, 0, 0));

		Entry.0 += 1;

		match Row.Cache {
			Hosted::Stage::Cache_Status::Hit => {
				Outcomes_Hits += 1;

				Entry.1 += 1;
			},

			Hosted::Stage::Cache_Status::Repair => Outcomes_Repairs += 1,

			Hosted::Stage::Cache_Status::Miss => {
				Outcomes_Misses += 1;

				Entry.2 += 1;
			},

			Hosted::Stage::Cache_Status::Skip => Outcomes_Skips += 1,

			Hosted::Stage::Cache_Status::Uncached => Outcomes_Uncached += 1,
		}

		if Row.Passed {
			Outcomes_Passed += 1;

			Entry.3 += 1;
		} else {
			Outcomes_Failed += 1;
		}
	}

	let Outcome_Stages: Vec<Outcome_Stage_Row> = Outcome_By_Stage
		.iter()
		.map(|(Stage, (Total, Hits, Misses, Passed))| {
			Outcome_Stage_Row {
				Stage: Stage.clone(),

				Total: *Total,

				Hits: *Hits,

				Misses: *Misses,

				Passed: *Passed,
			}
		})
		.collect();

	let Shard_Roots: Vec<Shard_Root_Row> = Sample
		.Shard_Roots
		.iter()
		.map(|(Shard, Root)| {
			Shard_Root_Row { Shard: Shard.clone(), Root: Root.clone() }
		})
		.collect();

	let Shard_Root_All = match Sample.Shard_Root_All.is_empty() {
		true => {
			match Shard_Roots.is_empty() {
				true => String::new(),

				false => {
					let Pairs: Vec<(String, String)> = Shard_Roots
						.iter()
						.map(|Each| (Each.Shard.clone(), Each.Root.clone()))
						.collect();

					Store::Shard::Merkle::Root_All_From_Roots(&Pairs)
				},
			}
		},

		false => Sample.Shard_Root_All.clone(),
	};

	let mut Shard_Provenance_Map: BBTreeMap<
		String,
		(u64, u64, u64, u64, u64, u64),
	> = BBTreeMap::new();

	for Stage in Stages
		.iter()
		.filter(|Each| Each.Stage.starts_with("Maintain.Provenance.Shard."))
	{
		let Shard =
			Stage.Stage["Maintain.Provenance.Shard.".len()..].to_string();

		if Shard.is_empty() {
			continue;
		}

		let Entry =
			Shard_Provenance_Map.entry(Shard).or_insert((0, 0, 0, 0, 0, 0));

		Entry.0 += Stage.Runs;

		Entry.1 += Stage.Hits;

		Entry.2 += Stage.Misses;

		Entry.3 += Stage.Uncached;

		Entry.4 += Stage.Failed;

		Entry.5 += Stage.Wall_Millis;
	}

	let mut Shard_Provenance: Vec<Shard_Provenance_Row> = Vec::new();

	let mut Emitted_Shards: BBTreeSet<String> = BBTreeSet::new();

	for Root_Row in &Shard_Roots {
		Emitted_Shards.insert(Root_Row.Shard.clone());

		let Counts = Shard_Provenance_Map
			.get(&Root_Row.Shard)
			.copied()
			.unwrap_or((0, 0, 0, 0, 0, 0));

		let (Runs, Hits, Misses, Uncached, Failed, Wall_Millis) = Counts;

		Shard_Provenance.push(Shard_Provenance_Row {
			Shard: Root_Row.Shard.clone(),

			Root: Root_Row.Root.clone(),

			Runs,

			Hits,

			Misses,

			Uncached,

			Failed,

			Recomputed: Runs.saturating_sub(Hits),

			Wall_Millis,
		});
	}

	for (Shard, (Runs, Hits, Misses, Uncached, Failed, Wall_Millis)) in
		&Shard_Provenance_Map
	{
		if Emitted_Shards.contains(Shard) {
			continue;
		}

		Shard_Provenance.push(Shard_Provenance_Row {
			Shard: Shard.clone(),

			Root: String::new(),

			Runs: *Runs,

			Hits: *Hits,

			Misses: *Misses,

			Uncached: *Uncached,

			Failed: *Failed,

			Recomputed: Runs.saturating_sub(*Hits),

			Wall_Millis: *Wall_Millis,
		});
	}

	let Shard_Provenance_Runs: u64 =
		Shard_Provenance.iter().map(|Each| Each.Runs).sum();

	let Shard_Provenance_Hits: u64 =
		Shard_Provenance.iter().map(|Each| Each.Hits).sum();

	let Shard_Provenance_Misses: u64 =
		Shard_Provenance.iter().map(|Each| Each.Misses).sum();

	let Shard_Provenance_Recomputed: u64 =
		Shard_Provenance.iter().map(|Each| Each.Recomputed).sum();

	let Shard_Provenance_Failed: u64 =
		Shard_Provenance.iter().map(|Each| Each.Failed).sum();

	let Shard_Provenance_Wall_Millis: u64 =
		Shard_Provenance.iter().map(|Each| Each.Wall_Millis).sum();

	let Certificate_Outcomes: Vec<Certificate_Outcome_Row> = Sample
		.Outcomes
		.iter()
		.filter(|Each| Each.Stage == crate::Validate::Certificate::Stage)
		.map(|Each| {
			Certificate_Outcome_Row {
				Name: Each.Name.clone(),

				Cache: Each.Cache.As_Str().to_string(),

				Why: Each.Why.As_Str().to_string(),

				Passed: Each.Passed,

				Input_Digest: Each.Input_Digest.clone(),

				Output_Digest: Each.Output_Digest.clone(),
			}
		})
		.collect();

	let Certificate_Outcome_Hits: u64 = Certificate_Outcomes
		.iter()
		.filter(|Each| Each.Cache == Hosted::Stage::Cache_Status::Hit.As_Str())
		.count() as u64;

	let Certificate_Outcome_Misses: u64 = Certificate_Outcomes
		.iter()
		.filter(|Each| Each.Cache == Hosted::Stage::Cache_Status::Miss.As_Str())
		.count() as u64;

	let Certificate_Outcome_Passed: u64 =
		Certificate_Outcomes.iter().filter(|Each| Each.Passed).count() as u64;

	let Certificate_Outcome_Failed: u64 =
		Certificate_Outcomes.len() as u64 - Certificate_Outcome_Passed;

	let Verification = match Sample.Test.is_some()
		|| Outcomes_Total > 0
		|| Test_Runs > 0
		|| Scenario_Runs > 0
		|| Sample.Parallel_Lanes.is_some()
		|| !Shard_Roots.is_empty()
		|| !Shard_Provenance.is_empty()
		|| Sample.Certificate.is_some()
		|| !Certificate_Outcomes.is_empty()
	{
		true => {
			Some(Verification_Row {
				Test: Sample.Test.clone(),

				Test_Runs,

				Test_Hits,

				Test_Misses,

				Test_Skips,

				Test_Uncached,

				Test_Failed,

				Test_Changed,

				Test_Wall_Millis,

				Test_Hit_Wall_Millis,

				Test_Rebuild_Wall_Millis,

				Test_Why,

				Shard_Runs,

				Shard_Failed,

				Shard_Wall_Millis,

				Scenario_Runs,

				Scenario_Hits,

				Scenario_Misses,

				Scenario_Uncached,

				Scenario_Failed,

				Scenario_Wall_Millis,

				Scenario_Rebuild_Wall_Millis,

				Parallel_Lanes: Sample.Parallel_Lanes.unwrap_or(0) as u64,

				Outcomes_Total,

				Outcomes_Validate,

				Outcomes_Gate,

				Outcomes_Test,

				Outcomes_Scenario,

				Outcomes_Other,

				Outcomes_Hits,

				Outcomes_Misses,

				Outcomes_Repairs,

				Outcomes_Skips,

				Outcomes_Uncached,

				Outcomes_Passed,

				Outcomes_Failed,

				Outcome_Stages,

				Shard_Roots,

				Shard_Root_All,

				Shard_Provenance,

				Shard_Provenance_Runs,

				Shard_Provenance_Hits,

				Shard_Provenance_Misses,

				Shard_Provenance_Recomputed,

				Shard_Provenance_Failed,

				Shard_Provenance_Wall_Millis,

				Certificate: Sample.Certificate.clone(),

				Certificate_Outcomes,

				Certificate_Outcome_Hits,

				Certificate_Outcome_Misses,

				Certificate_Outcome_Passed,

				Certificate_Outcome_Failed,
			})
		},

		false => None,
	};

	let Documentation = {
		let mut Row = Sample.Documentation.clone();

		for Stage in Stages
			.iter()
			.filter(|Each| Each.Stage.starts_with("Maintain.Documentation"))
		{
			let Target = Row.get_or_insert_with(Default::default);

			if Stage.Stage == "Maintain.Documentation.Gc" {
				Target.Documentation_Gc_Runs += Stage.Runs;
			} else if Stage.Stage == "Maintain.Documentation.Gc.Pruned" {
				Target.Documentation_Gc_Pruned += Stage.Runs;
			} else if Stage.Stage == "Maintain.Documentation.Publish.Gc.Pruned"
			{
				Target.Publish_Gc_Pruned += Stage.Runs;
			} else if Stage.Stage.starts_with("Maintain.Documentation.Publish")
			{
				Target.Publish_Hits += Stage.Hits;

				Target.Publish_Misses += Stage.Misses;

				Target.Publish_Repairs += Stage.Repairs;

				if Stage.Failed == 0 {
					Target.Publish_Verified += Stage.Runs;
				} else {
					Target.Publish_Failures += Stage.Failed;
				}
			} else {
				Target.Documentation_Hits += Stage.Hits;

				Target.Documentation_Misses += Stage.Misses;

				Target.Documentation_Repairs += Stage.Repairs;

				Target.Documentation_Uncached += Stage.Uncached;

				Target.Documentation_Changed += Stage.Changed;

				Target.Documentation_Failures += Stage.Failed;
			}

			Target.Uncached += Stage.Uncached;

			Target.Changed += Stage.Changed;

			Target.Merge_Why(&Stage.Why);
		}

		Row
	};

	let Package = match Sample.Package.clone() {
		Some(Row) => Some(Row),

		None => {
			let mut Row = Package::Row::default();

			for Stage in Stages.iter().filter(|Each| {
				Each.Stage == "Maintain.Package"
					|| Each.Stage == "Maintain.Package.Copy"
			}) {
				let Copy = Stage.Stage == "Maintain.Package.Copy";

				Row.Fold_Stage_Row(Copy, Stage);
			}

			match Row.Is_Empty() {
				true => None,

				false => Some(Row),
			}
		},
	};

	Report {
		Schema: String::from(Schema),

		Stages,

		Cache_Layout: Sample.Cache_Layout.clone(),

		Cache: Sample.Cache.as_ref().map(|Snapshot| {
			let mut Row = Cache_Row::from(Snapshot);

			Row.Shards = Sample
				.Shards
				.as_deref()
				.unwrap_or(&[])
				.iter()
				.map(Cache_Shard_Row::from)
				.collect();

			Row
		}),

		Fact_Scan: Sample.Fact_Scan.as_ref().map(Fact_Row::from),

		Side_Pass: Sample.Side_Pass.as_ref().map(Side_Pass::Row::from),

		Scan: Sample.Scan.as_ref().map(Scan_Row::from),

		Documentation,

		Package,

		Package_Prune: Sample.Package_Prune.clone(),

		Selection,

		Verification,

		Verification_Prune: Sample.Verification_Prune.clone(),

		Pipeline: Sample.Pipeline.clone(),

		Execution: Sample.Execution.as_ref().map(Execution_Row::from),

		Fanout: Fanout_Row {
			Stages: Stage_Set.len(),

			Owners: Owner_Set.len(),

			Runs,

			Failed,
		},
	}
}

use Common::Notice::ContainerCount;
use bbtree::unsync::{BBTreeMap, BBTreeSet};

use ::PerformanceDocumentation::Why_Row;
use crate::Performance::Metrics::Cache::Row::Struct as Cache_Row;
use crate::Performance::Metrics::Cache::Shard::Struct as Cache_Shard_Row;
use crate::Performance::Metrics::Execution::Row::Struct as Execution_Row;
use crate::Performance::Metrics::Fact::Struct as Fact_Row;
use crate::Performance::Metrics::Package;
use crate::Performance::Metrics::Report::Fanout::Struct as Fanout_Row;
use crate::Performance::Metrics::Report::Row::Struct as Report;
use crate::Performance::Metrics::Report::Schema::Const as Schema;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
use crate::Performance::Metrics::Scan::Struct as Scan_Row;
use crate::Performance::Metrics::Selection::Counts::Struct as Selection;
use crate::Performance::Metrics::Selection::Row::Struct as Selection_Row;
use crate::Performance::Metrics::Side_Pass;
use crate::Performance::Metrics::Stage::Cache_Counts::Struct as Stage_Cache_Counts;
use crate::Performance::Metrics::Stage::Row::Struct as Stage_Row;
use crate::Performance::Metrics::Verification::Certificate_Outcome::Struct as Certificate_Outcome_Row;
use crate::Performance::Metrics::Verification::Outcome_Stage::Struct as Outcome_Stage_Row;
use crate::Performance::Metrics::Verification::Row::Struct as Verification_Row;
use crate::Performance::Metrics::Verification::Shard_Provenance::Struct as Shard_Provenance_Row;
use crate::Performance::Metrics::Verification::Shard_Root::Struct as Shard_Root_Row;
