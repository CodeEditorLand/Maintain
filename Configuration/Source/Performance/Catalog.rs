//! # Performance::Catalog: the one portable benchmark and relative-budget table
//!
//! ## Contract
//!
//! - `Rows()`: the closed benchmark table covering every `Dimension` with
//!   relative basis-point tolerances and minimum sample counts.
//! - `Find(ID)`: looks one benchmark up by stable ID.
//! - `Validate()`: structural findings for empty/duplicate IDs, empty
//!   descriptions, unknown units, non-relative (zero) tolerances, missing
//!   dimensions, invalid sample floors and mismatched source/extractor pairs.
//! - `Plan_JSON()`: deterministic machine-readable catalog projection for
//!   `Maintain Performance --Plan --JSON`.
//! - `MUST` keep generated/bundle size rows pointing at the size owner's typed
//!   `Hosted::Stage::Budget::Report` samples (`size.generated`, `size.bundle`)
//!   instead of maintaining a second size inventory.
//!
//! ## Limits
//!
//! - Rows define measurement sources and relative budgets only; they never run
//!   builds, launch apps or write traces.

/// Every benchmark row in catalog order.
pub fn Rows() -> &'static [Benchmark] {
	static ROWS:&[Benchmark] = &[
		Benchmark {
			ID:"build.cold",

			Dimension:Dimension::Cold_Build,

			Title:"Cold build wall time",

			Description:"Sum of recorded stage wall times from a cold Maintain build stage trace (`Hosted::Stage` default sink).",

			Unit:"milliseconds",

			Regression_Basis_Points:1_500,

			Improvement_Basis_Points:1_500,

			Minimum_Samples:3,

			Source:Source::Stage_Trace,

			Extract:Extract::Stage_Total_Wall,
		},
		Benchmark {
			ID:"build.warm",

			Dimension:Dimension::Warm_Build,

			Title:"Warm build wall time",

			Description:"Sum of recorded stage wall times from a warm Maintain build stage trace.",

			Unit:"milliseconds",

			Regression_Basis_Points:1_500,

			Improvement_Basis_Points:1_500,

			Minimum_Samples:3,

			Source:Source::Stage_Trace,

			Extract:Extract::Stage_Total_Wall,
		},
		Benchmark {
			ID:"build.incremental-change-to-package",

			Dimension:Dimension::Incremental_Change_To_Package,

			Title:"Incremental change-to-package wall time",

			Description:"Sum of recorded stage wall times from an incremental change-to-package Maintain build stage trace.",

			Unit:"milliseconds",

			Regression_Basis_Points:1_500,

			Improvement_Basis_Points:1_500,

			Minimum_Samples:3,

			Source:Source::Stage_Trace,

			Extract:Extract::Stage_Total_Wall,
		},
		Benchmark {
			ID:"startup.packaged",

			Dimension:Dimension::Startup,

			Title:"Packaged startup latency",

			Description:"Duration of the `startup` packaged-launch step in a `land.scenario-runner.report/1` report.",

			Unit:"milliseconds",

			Regression_Basis_Points:2_000,

			Improvement_Basis_Points:2_000,

			Minimum_Samples:3,

			Source:Source::Scenario_Report,

			Extract:Extract::Scenario_Step { Prefix:"startup" },
		},
		Benchmark {
			ID:"startup.mountain-log",

			Dimension:Dimension::Startup,

			Title:"Mountain startup-ready latency",

			Description:"Startup-ready milliseconds parsed from existing Mountain `[Boot] [Perf] Startup ready in <N>ms` log lines.",

			Unit:"milliseconds",

			Regression_Basis_Points:2_000,

			Improvement_Basis_Points:2_000,

			Minimum_Samples:3,

			Source:Source::Mountain_Log,

			Extract:Extract::Mountain_Startup,
		},
		Benchmark {
			ID:"activation.extension-host",

			Dimension:Dimension::Extension_Activation,

			Title:"Extension activation latency",

			Description:"Maximum activation latency from host start to the last activation event in the extension-host log segment (`Test::Scenario::Log::Segment`).",

			Unit:"milliseconds",

			Regression_Basis_Points:2_000,

			Improvement_Basis_Points:2_000,

			Minimum_Samples:3,

			Source:Source::Extension_Host_Log,

			Extract:Extract::Extension_Activation,
		},
		Benchmark {
			ID:"ipc.round-trip",

			Dimension:Dimension::IPC_Round_Trip,

			Title:"IPC round-trip latency",

			Description:"Durations of `ipc-round-trip`/`ipc-round-trip-*` request steps in a `land.scenario-runner.report/1` report.",

			Unit:"milliseconds",

			Regression_Basis_Points:2_000,

			Improvement_Basis_Points:2_000,

			Minimum_Samples:3,

			Source:Source::Scenario_Report,

			Extract:Extract::Scenario_Step { Prefix:"ipc-round-trip" },
		},
		Benchmark {
			ID:"memory.build-peak",

			Dimension:Dimension::Peak_Memory,

			Title:"Build peak memory",

			Description:"Maximum recorded `Peak_Memory_Bytes` from a Maintain build stage trace (`Hosted::Stage` own-process high-water mark).",

			Unit:"bytes",

			Regression_Basis_Points:1_500,

			Improvement_Basis_Points:1_500,

			Minimum_Samples:3,

			Source:Source::Stage_Trace,

			Extract:Extract::Stage_Peak_Memory,
		},
		Benchmark {
			ID:"size.generated",

			Dimension:Dimension::Generated_Size,

			Title:"Generated artifact size",

			Description:"Generated artifact bytes summed from the size owner's typed `Ownership::Size::Model::Report` entries (`generated-rust`, `generated-typescript`, `manifest`).",

			Unit:"bytes",

			Regression_Basis_Points:1_000,

			Improvement_Basis_Points:1_000,

			Minimum_Samples:1,

			Source:Source::Size_Report,

			Extract:Extract::Size_Categories { Categories:&["generated-rust", "generated-typescript", "manifest"] },
		},
		Benchmark {
			ID:"size.bundle",

			Dimension:Dimension::Bundle_Size,

			Title:"Bundle size",

			Description:"Bundle bytes summed from the size owner's typed `Ownership::Size::Model::Report` entries (`bundle`, `package`).",

			Unit:"bytes",

			Regression_Basis_Points:1_000,

			Improvement_Basis_Points:1_000,

			Minimum_Samples:1,

			Source:Source::Size_Report,

			Extract:Extract::Size_Categories { Categories:&["bundle", "package"] },
		},
	];

	ROWS
}

/// Look one benchmark up by stable ID.
pub fn Find(ID:&str) -> Option<&'static Benchmark> {
	Rows().iter().find(|Each| Each.ID == ID)
}

/// Structural catalog findings; empty means the table is valid.
pub fn Validate() -> Vec<String> {
	let mut Findings:Vec<String> = Vec::new();

	let mut Seen:std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();

	for Row in Rows() {
		if Row.ID.is_empty() || !Seen.insert(Row.ID) {
			Findings.push(format!("benchmark id `{}` is empty or repeated", Row.ID));
		}

		if Row.Title.is_empty() || Row.Description.is_empty() {
			Findings.push(format!("benchmark `{}` has an empty title or description", Row.ID));
		}

		if Row.Unit != "milliseconds" && Row.Unit != "bytes" {
			Findings.push(format!("benchmark `{}` has unknown unit `{}`", Row.ID, Row.Unit));
		}

		if Row.Regression_Basis_Points == 0 || Row.Improvement_Basis_Points == 0 {
			Findings.push(format!("benchmark `{}` must use positive relative basis-point tolerances", Row.ID));
		}

		if Row.Minimum_Samples == 0 {
			Findings.push(format!("benchmark `{}` must require at least one sample", Row.ID));
		}

		let Compatible = match (Row.Source, Row.Extract) {
			(Source::Stage_Trace, Extract::Stage_Total_Wall | Extract::Stage_Peak_Memory) => true,

			(Source::Scenario_Report, Extract::Scenario_Step { .. }) => true,

			(Source::Extension_Host_Log, Extract::Extension_Activation) => true,

			(Source::Mountain_Log, Extract::Mountain_Startup) => true,

			(Source::Size_Report, Extract::Size_Categories { .. }) => true,

			_ => false,
		};

		if !Compatible {
			Findings.push(format!("benchmark `{}` source `{}` does not match extractor `{}`", Row.ID, Row.Source.As_Str(), Row.Extract.Label()));
		}
	}

	for Dimension in Dimension::All() {
		if !Rows().iter().any(|Each| Each.Dimension == Dimension) {
			Findings.push(format!("dimension `{}` has no benchmark row", Dimension.As_Str()));
		}
	}

	Findings
}

/// Machine-readable catalog projection for `Maintain Performance --Plan --JSON`.
pub fn Plan_JSON() -> serde_json::Value {
	serde_json::json!({
		"Schema":"land.performance.catalog/1",
		"Rows":Rows().iter().map(|Each| serde_json::json!({
			"ID":Each.ID,
			"Dimension":Each.Dimension.As_Str(),
			"Title":Each.Title,
			"Description":Each.Description,
			"Unit":Each.Unit,
			"Regression_Basis_Points":Each.Regression_Basis_Points,
			"Improvement_Basis_Points":Each.Improvement_Basis_Points,
			"Minimum_Samples":Each.Minimum_Samples,
			"Source":Each.Source.As_Str(),
			"Extract":Each.Extract.Label(),
		})).collect::<Vec<_>>(),
	})
}

use super::Model::{Benchmark, Dimension, Extract, Source};
