//! # Performance::Contract: paths, schema and exact command vocabulary
//!
//! ## Contract
//!
//! - `Schema`: the structured report schema tag owned by
//!   `Hosted::Stage::Budget` (`land.performance.report/1`).
//! - `Namespace`, `Baseline_Name` and `Report_Name`: the existing
//!   `Hosted::Stage::Cache` manager namespace and slots holding the accepted
//!   host-local baseline and latest evaluated report; no JSON file is added
//!   under `Target` or a new store.
//! - `Join(Root, Relative)`: joins a forward-slashed repository-relative path
//!   onto the Land root so Windows and POSIX resolve the same file.
//! - Command constants name the exact `Maintain Performance` invocations and
//!   the existing owner commands that produce benchmark traces when the build
//!   hold lifts.
//!
//! ## Limits
//!
//! - Holds no policy, parsing or decision logic; sibling modules own those.

/// Structured performance report schema tag.
pub const Schema:&str = Hosted::Stage::Budget::REPORT_SCHEMA;

/// Stage-cache namespace holding performance reports.
pub const Namespace:&str = "performance";

/// Stage-cache slot holding the accepted host-local baseline report.
pub const Baseline_Name:&str = "baseline";

/// Stage-cache slot holding the latest evaluated report.
pub const Report_Name:&str = "report";

/// Exact command that prints the benchmark catalog and relative budgets.
pub const Plan_Command:&str = "cargo run -q -p Maintain -- Performance --Plan";

/// Exact command that evaluates recorded samples against the accepted baseline.
pub const Check_Command:&str = "cargo run -q -p Maintain -- Performance --Check";

/// Exact command that accepts the recorded report as the new baseline.
pub const Accept_Baseline_Command:&str =
	"cargo run -q -p Maintain -- Performance --AcceptBaseline";

/// Example cold-build trace command: the existing `Hosted::Stage` default sink
/// writes canonical JSON lines to standard error.
pub const Cold_Build_Trace_Command:&str =
	"LAND_REACTOR_BUILD=1 Maintain Build --Profile debug-bundled --Package 2> Target/performance/build-cold.jsonl";

/// Example warm-build trace command (same inputs, warm caches).
pub const Warm_Build_Trace_Command:&str =
	"LAND_REACTOR_BUILD=1 Maintain Build --Profile debug-bundled --Package 2> Target/performance/build-warm.jsonl";

/// Example incremental change-to-package trace command (touch one input between
/// the warm baseline and this run).
pub const Incremental_Build_Trace_Command:&str =
	"LAND_REACTOR_BUILD=1 Maintain Build --Profile debug-bundled --Package 2> Target/performance/build-incremental.jsonl";

/// Example scenario report command for packaged startup and IPC round-trip
/// benchmarks (`Maintain Test --Scenario` writes `land.scenario-runner.report/1`).
pub const Scenario_Report_Command:&str =
	"Maintain Test --Scenario <benchmark-scenario.toml> --Scenario-Argument package_directory=<pkg> --Output Target/performance/scenario.json";

/// Exact packaged startup benchmark command (existing scenario runner owner).
pub const Startup_Command:&str =
	"Maintain Test --Scenario Element/Maintain/Configuration/Source/Performance/Scenario/Startup.toml --Scenario-Argument package_directory=<pkg> --Output Target/performance/startup.json";

/// Exact attach-only IPC round-trip benchmark command (existing scenario runner
/// owner).
pub const IPC_Command:&str =
	"Maintain Test --Scenario Element/Maintain/Configuration/Source/Performance/Scenario/IPC.toml --Output Target/performance/ipc.json";

/// Exact sample-record commands for every benchmark dimension; trace paths are
/// produced by the existing owner commands above and reports are stored in the
/// existing stage-cache manager (`performance/report`, `performance/baseline`).
pub const Record_Commands:&[&str] = &[
	"Maintain Performance --Sample build.cold=Target/performance/build-cold.jsonl --Sample build.warm=Target/performance/build-warm.jsonl --Sample build.incremental-change-to-package=Target/performance/build-incremental.jsonl --Sample memory.build-peak=Target/performance/build-cold.jsonl --Sample startup.packaged=Target/performance/startup.json --Sample ipc.round-trip=Target/performance/ipc.json --Sample activation.extension-host=<extension-host.log> --Sample size.generated --Sample size.bundle",
	"Maintain Performance --Check",
	"Maintain Performance --AcceptBaseline",
];

/// Join a forward-slashed repository-relative path onto the Land root.
pub fn Join(Root:&std::path::Path, Relative:&str) -> std::path::PathBuf {
	let mut Out = Root.to_path_buf();

	for Part in Relative.split('/') {
		if !Part.is_empty() {
			Out.push(Part);
		}
	}

	Out
}
