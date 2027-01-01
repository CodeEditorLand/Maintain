//! # PerformanceCore::Contract: paths, schema and exact command vocabulary
//!
//! ## Contract
//!
//! - `Schema`: the structured report schema tag owned by
//!   `Hosted::Stage::Budget` (`land.performance.report/1`).
//! - `Namespace`, `Baseline_Name` and `Report_Name`: the existing
//!   `Hosted::Stage::Cache` manager namespace and slots holding the accepted
//!   host-local baseline and latest evaluated report; no JSON file is added
//!   under `Target` or a new store.
//! - Command constants name the exact `Maintain Performance` invocations and
//!   the existing owner commands that produce benchmark traces when the build
//!   hold lifts.
//! - Startup-phase and extension-activation rows read the existing hooks
//!   without a new telemetry schema: Mountain `otel_span!`/`otel_event!`
//!   lifecycle spans and `mountain:lifecycle:phase` events plus
//!   `land:mountain:session:start` collected as OTLP JSON payloads from the
//!   `/v1/traces` endpoint, `Mountain.dev.log` for the `[Boot] [Perf] Startup
//!   ready in <N>ms` line, the extension-host log for the `*` activation burst
//!   and the scenario report for the `sky-bridge-install` observe step.
//! - The post-scan configuration re-merge phase was removed (task-144); its old
//!   span is not emitted and no benchmark row exists. The single merge is
//!   measured by `startup.phase.configuration-initialize`.
//!
//! ## Limits
//!
//! - Holds no policy, parsing or decision logic; sibling modules own those.

/// Structured performance report schema tag.
pub const Schema: &str = Hosted::Stage::Budget::REPORT_SCHEMA;

/// Stage-cache namespace holding performance reports.
pub const Namespace: &str = "performance";

/// Stage-cache slot holding the accepted host-local baseline report.
pub const Baseline_Name: &str = "baseline";

/// Stage-cache slot holding the latest evaluated report.
pub const Report_Name: &str = "report";

/// Stage-cache slot holding the latest unified metrics report.
pub const Metrics_Report_Name: &str = "metrics-report";

/// Stage-cache slot holding the accepted unified metrics baseline.
pub const Metrics_Baseline_Name: &str = "metrics-baseline";

/// Exact command that prints the benchmark catalog and relative budgets.
pub const Plan_Command: &str = "cargo run -q -p Maintain -- Performance --Plan";

/// Exact command that evaluates recorded samples against the accepted baseline.
pub const Check_Command: &str =
	"cargo run -q -p Maintain -- Performance --Check";

/// Exact command that builds and stores the unified metrics report from stage
/// traces.
pub const Metrics_Command: &str = "Maintain Performance --Metrics --Sample build.cold=Target/performance/build-cold.jsonl --Sample build.warm=Target/performance/build-warm.jsonl --Sample build.incremental-change-to-package=Target/performance/build-incremental.jsonl";

/// Exact command that accepts the unified metrics report as the metrics
/// baseline.
pub const Metrics_Baseline_Command: &str = "Maintain Performance --Metrics --MetricsBaseline --Sample build.cold=Target/performance/build-cold.jsonl --Sample build.warm=Target/performance/build-warm.jsonl --Sample build.incremental-change-to-package=Target/performance/build-incremental.jsonl";

/// Exact command that exports the stored unified metrics report as JSONL.
pub const Metrics_Export_Command: &str =
	"Maintain Performance --MetricsOutput Target/performance/metrics.jsonl";

/// Exact command that accepts the recorded report as the new baseline.
pub const Accept_Baseline_Command: &str =
	"cargo run -q -p Maintain -- Performance --AcceptBaseline";

/// Example cold-build trace command: the existing `Hosted::Stage` default sink
/// writes canonical JSON lines to standard error.
pub const Cold_Build_Trace_Command: &str = "LAND_REACTOR_BUILD=1 Maintain Build --Profile debug-bundled --Package 2> Target/performance/build-cold.jsonl";

/// Example warm-build trace command (same inputs, warm caches).
pub const Warm_Build_Trace_Command: &str = "LAND_REACTOR_BUILD=1 Maintain Build --Profile debug-bundled --Package 2> Target/performance/build-warm.jsonl";

/// Example incremental change-to-package trace command (touch one input between
/// the warm baseline and this run).
pub const Incremental_Build_Trace_Command: &str = "LAND_REACTOR_BUILD=1 Maintain Build --Profile debug-bundled --Package 2> Target/performance/build-incremental.jsonl";

/// Example scenario report command for packaged startup and IPC round-trip
/// benchmarks (`Maintain Test --Scenario` writes
/// `land.scenario-runner.report/1`).
pub const Scenario_Report_Command: &str = "Maintain Test --Scenario <benchmark-scenario.toml> --Scenario-Argument package_directory=<pkg> --Output Target/performance/scenario.json";

/// Exact packaged startup benchmark command (existing scenario runner owner).
pub const Startup_Command: &str = "Maintain Test --Scenario Element/Maintain/Configuration/Source/Performance/Scenario/Startup.toml --Scenario-Argument package_directory=<pkg> --Output Target/performance/startup.json";

/// Example packaged Mountain trace build: the existing `Telemetry` Cargo
/// feature plus the compile-time `Capture`/`Emit` constants enabled, packaged
/// into the portable built root. `CargoFeatures` is a plan-critical key and
/// cannot be overridden with `--Env`; the Telemetry feature travels through
/// the Tauri cargo passthrough with the canonical debug-bundled feature list
/// (`FeatureCore,DebugREPL,DevLog`) preserved, so the one package still
/// carries DebugREPL and DevLog. The `Trace`/`Record` runtime environment is
/// supplied by the launcher, not baked here.
pub const Trace_Build_Command: &str = "Maintain Build --Profile debug-bundled --Env Capture=true --Env Emit=true --Package -- --no-bundle --features FeatureCore,DebugREPL,DevLog,Telemetry";

/// Example packaged Mountain launch environment for one trace capture: the
/// dev-log sink (`Record=1`) and lifecycle/extensions/config/cocoon tags,
/// the OTLP receiver endpoint (`Pipe`, `/v1/traces`) and the existing
/// `CdpPort`/`DebugREPL`/`DebugREPLPort` control-plane keys. The OTLP JSON
/// payloads received on `Pipe` are saved as the `--Sample` trace files for
/// the `startup.phase.*` rows; `Mountain.dev.log` is the
/// `startup.mountain-log` trace and the extension-host log is the
/// `activation.*` trace.
pub const Trace_Environment: &str = "Record=1;Trace=lifecycle,extensions,config,cocoon;Pipe=http://127.0.0.1:<collector-port>;CdpPort=<cdp-port>;DebugREPL=1;DebugREPLPort=<repl-port>";

/// Example Sky webview trace capture: CDP `Performance`/`Tracing` during
/// workbench boot on the launched app's `CdpPort` (see the
/// `land-app-testing` skill); the budgeted `startup.sky-bridge-install` row
/// reads the existing scenario report's `sky-bridge-install` observe step.
pub const Sky_Bridge_Trace_Command: &str = "Maintain Test --Scenario Element/Maintain/Configuration/Source/Performance/Scenario/Startup.toml --Scenario-Argument package_directory=<pkg> --Output Target/performance/startup.json";

/// Example Cocoon bootstrap CPU profile command (existing Node `--cpu-prof`
/// flag on the Cocoon sidecar entry) and the OTLP `maincontext.*` spans the
/// Cocoon `Hooks/Telemetry` hook posts to the same `Pipe` endpoint; both are
/// evidence for the `activation.*` rows, not a separate benchmark source.
pub const Cocoon_Profile_Command: &str = "node --cpu-prof --cpu-prof-dir=Target/performance <package>/app/cocoon/Main.js";

/// Exact attach-only IPC round-trip benchmark command (existing scenario runner
/// owner).
pub const IPC_Command: &str = "Maintain Test --Scenario Element/Maintain/Configuration/Source/Performance/Scenario/IPC.toml --Output Target/performance/ipc.json";

/// Exact sample-record commands for every benchmark dimension; trace paths are
/// produced by the existing owner commands above and reports are stored in the
/// existing stage-cache manager (`performance/report`, `performance/baseline`).
pub const Record_Commands: &[&str] = &[
	"Maintain Performance --Sample build.cold=Target/performance/build-cold.jsonl --Sample build.warm=Target/performance/build-warm.jsonl --Sample build.incremental-change-to-package=Target/performance/build-incremental.jsonl --Sample memory.build-peak=Target/performance/build-cold.jsonl --Sample startup.packaged=Target/performance/startup.json --Sample startup.sky-bridge-install=Target/performance/startup.json --Sample startup.mountain-log=Target/performance/Mountain.dev.log --Sample startup.phase.prelude=Target/performance/mountain-otlp-cold.json --Sample startup.phase.setup=Target/performance/mountain-otlp-cold.json --Sample startup.phase.configuration-initialize=Target/performance/mountain-otlp-cold.json --Sample startup.phase.extensions-scan.cache-hit=Target/performance/mountain-otlp-cold.json --Sample startup.phase.extensions-scan.live=Target/performance/mountain-otlp-live.json --Sample startup.phase.vine-start=Target/performance/mountain-otlp-cold.json --Sample startup.phase.air-start=Target/performance/mountain-otlp-cold.json --Sample startup.phase.cocoon-start=Target/performance/mountain-otlp-cold.json --Sample startup.phase.post-setup=Target/performance/mountain-otlp-cold.json --Sample ipc.round-trip=Target/performance/ipc.json --Sample activation.extension-host=<extension-host.log> --Sample activation.extension-host.burst=<extension-host.log> --Sample size.generated --Sample size.bundle",

	"Maintain Performance --Check",

	"Maintain Performance --AcceptBaseline",
];
