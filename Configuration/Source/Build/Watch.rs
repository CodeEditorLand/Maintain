//! # Build::Watch: filesystem-change-driven incremental development loop
//!
//! ## Contract
//!
//! - `Skipped(Path) -> bool`: whether one root-relative path is an output or
//!   metadata path the loop never treats as an input: `.git/**`, the shared
//!   `Hosted::Watch::Ignore::Default` segments, `Target/Knowledge.redb`,
//!   `.config/land/generated/**`, `Element/**/Generated/**` and generated
//!   rustdoc under `Element/**/Documentation/Rust/**`.
//! - `Normalize(Root, Path) -> Option<String>`: root-relative slash-normalized
//!   path for one changed path; `None` when the path is outside `Root`, empty,
//!   contains a parent/root/prefix component, exceeds `Maximum_Path_Length` or
//!   is `Skipped`.
//! - `Batch`: one deterministic normalized, deduplicated, ascending changed
//!   path batch with `Offered` and `Dropped` counters. `From_Events` consumes
//!   `Hosted::Watch::Event::Event`s and `From_Paths` normalizes explicit paths.
//! - `Map(Root, &Batch) -> Result<Plan, String>`: maps the changed files to
//!   affected work through the existing owners only:
//!   - `Validate::Impact::Query(Root, &Batch.Paths)` is the one impact graph
//!     query: its embedded `Validate::Select` plan (via
//!     `Select::Build_With_Changed`) supplies the affected owners, validators,
//!     gates, rows, unit/vitest anchors, scenarios, probes and knowledge shards
//!     (`Validate::Shard` over `Store::Shard`), and its closure supplies the
//!     affected fact families, generated artifacts, generation-ledger
//!     producers, stage ids and knowledge shards;
//!   - the impact stage ids resolve to `Build::Pipeline::Stage::Enum` nodes and are
//!     ordered through `Build::Pipeline::Graph::Order_Stages::Fn`; each stage carries its
//!     semantic `Checkpoint_Key()` (the shared stage identity, never a second
//!     cache); an unmapped changed file (`Full_Fallback`) selects every
//!     semantic stage through `Order_Stages(Stage::All())` and, like a
//!     `Validate::Select::Mode::Full` / `Full_Fallback` selection, sets
//!     `Plan::Bypasses_Cache()` so a full cycle never resumes a checkpoint;
//!   - `Test::Impact::Build` selects the affected Rust, vitest and TypeScript
//!     suites and negative controls from the same changed-file list;
//!   - an empty batch is unchanged: no stage, shard, validator, gate or suite.
//! - `Run(Root, &Plan, DryRun)` / `Run_With(Root, &Plan, DryRun, Stage_Run,
//!   Verification_Run, Test_Run)`: executes only the affected work:
//!   - writing stage work runs only for the planned stages, in DAG order,
//!     through `Build::Pipeline::Execution::Run_Stages_Deferred::Fn` with checkpoint/resume
//!     over the shared verification ledger, or
//!     `Build::Pipeline::Execution::Run_Stages_Full_Deferred::Fn` when
//!     `Plan::Bypasses_Cache()` (full fallback or full verification selection)
//!     so full/release cycles bypass every stage checkpoint and the cycle owns
//!     the single verification prune; either path holds the single-builder lock
//!     `Build::Transaction::Lock::Fn`; a busy lock refuses the cycle before any
//!     stage, check or suite runs;
//!   - verification runs the selected gate and validator checks through
//!     `Gate::Incremental::Run_With_Plan` on the shared `Hosted::Stage::Cache`
//!     outcome cache; a failed outcome stops before the selected tests;
//!     selected scenarios bypass their cache through the same
//!     `Plan::Bypasses_Cache()` predicate;
//!   - tests run the selected suites through `Test::Shard::Run` inside one
//!     `Test::Cache::Defer_Maintenance_Scope` (the cycle owns the single
//!     pre-run invalidation and post-run prune) and never narrow an
//!     unknown-affected change; the emitted test metrics carry the same
//!     `Plan::Bypasses_Cache()` release/bypass flag;
//!   - `DryRun` writes nothing and invokes no stage, check or test executor;
//!     the caller prints the plan with `Plan::Print`.
//!   - verification cache maintenance runs once per cached, changed, non-dry
//!     cycle: `Invalidate_Plan` invalidates cross-owner verification outcomes
//!     before stages and `Prune_Plan` runs one generic prune over the
//!     verification namespaces not owned by `Gate::Incremental` or
//!     `Validate::Prune_Ledger` (`Generic_Prune_Excluded_Namespaces`;
//!     Gate-owned and Validate-owned namespaces are pruned once inside their
//!     own passes); `Plan::Bypasses_Cache()` (Full/Release/`Full_Fallback`)
//!     skips verification invalidation and prune entirely (scan-cache
//!     invalidation still runs), `DryRun` writes nothing and an unchanged plan
//!     (no changed path) returns before any work, matching the deferred
//!     pipeline and scenario bypass semantics; each changed non-dry cycle
//!     clears the process-local verification and package prune snapshots before
//!     running so a failed or bypass cycle that skips maintenance reports no
//!     stale prune while a successful cached cycle repopulates them via
//!     `Prune_Plan`;
//!   - a non-dry, changed `Run` records the compact impact-graph rows best
//!     effort through `Validate::Impact::Persist(Root)` after the cycle, then
//!     attaches this cycle's prune and `Plan::Impact_Closure()` to the nested
//!     `Pipeline` report (`With_Verification_Prune`/`With_Impact`), records the
//!     same closure in `Report::Impact`, and re-emits that Pipeline row before
//!     the test/verification metrics so the stored `Pipeline::Row::Struct` and
//!     top-level `verification_prune`/`impact` describe this cycle; `Run_With`
//!     keeps its injected seam, dry runs and unchanged plans write nothing.
//! - `Report::To_JSON` / `Report::To_JSONL` / `Report::Print`: deterministic
//!   projections of one cycle (summary counters, nested `pipeline` report,
//!   selected verification outcomes, test summary, additive top-level `impact`
//!   closure from `Report::Impact` on changed non-dry cycles and additive
//!   `verification_prune` from the shared `Validate::Incremental::Prune_Report`
//!   when a cached non-dry cycle pruned; dry/unchanged cycles leave both
//!   null/absent while bypass cycles carry the impact closure but no prune).
//!   Additive `Shard_Provenance`/`Certificate_Outcomes` fields snapshot
//!   `Provenance::Shard::Report_JSON` and
//!   `Validate::Certificate::Outcomes_JSON` at the cycle root for non-dry,
//!   changed cycles (`None` -> JSON null on dry/unchanged/unavailable); JSON
//!   and the `kind=watch` JSONL summary carry `shard_provenance` and
//!   `certificate_outcomes`, and JSONL emits `kind=shard-provenance`,
//!   `kind=certificate-outcomes` and `kind=impact` lines when present.
//!   `Plan::To_JSON` keeps its existing flat impact fields and adds the nested
//!   `impact` closure object from `Plan::Impact_Closure()`.
//! - `Loop`: the debounced watch scope wrapping the shared
//!   `Hosted::Watch::Session::Session` (over `Hosted::Debounce::Coalescer::Coalescer`); `Submit`
//!   forwards events, `Arm_After` exposes the timer arm, `Pump(Generation)`
//!   drains aged events into a `Batch`, maps the plan and runs it, `Flush`
//!   drains every pending event, and `Dispose` closes the scope. It owns no
//!   watcher loop, timer, debounce, cache, ledger, shard table or stage list.
//! - `MUST NOT` create a second watcher, debounce, cache, ledger, shard table
//!   or stage list; `Hosted::Watch`, `Hosted::Execution`/`::Runtime::Pool`,
//!   `Hosted::Stage::Cache`, `Hosted::FactScan` (through the Rest fact stage's
//!   per-file scan cache), `Build::Pipeline`, `Validate::Select`,
//!   `Validate::Shard`, `Gate::Incremental`, `Test::Impact`,
//!   `Regenerate::Checkpoint` and `Build::Transaction::Lock` are the owners.
//! - `MUST` run writing stages one at a time under the single-builder lock
//!   (single writer); independent read-only checks run through the existing
//!   bounded Maintain pool (`Runtime::Pool` over `Hosted::Execution`) inside
//!   their owners, never a second pool or thread spawn.
//!
//! ## Limits
//!
//! - Mapping is declaration-level (`Build::Pipeline` selectors,
//!   `Validate::Select` metadata, `Test::Impact` anchors); it never guesses
//!   from source text. Any unmapped changed file falls back to every stage and
//!   the complete verification matrix.
//! - The loop never sleeps, polls or spawns an OS watcher: the caller feeds
//!   events and arms `Hosted::Debounce::Timer::Timer` from `Arm_After`.
//! - A stage body cannot be interrupted once started; a failed stage, a failed
//!   verification outcome or a failed test is reported and stops later work.
//! - `DryRun` prints nothing itself; it executes no stage, check or test and
//!   leaves the plan to the caller (`Plan::Print`).
//! - `Test::Impact::Build` re-derives its own `Validate::Select` plan from the
//!   same changed-file list; both selections are read-only metadata reads.
//!
//! ## Hierarchy
//!
//! - Const leaves: Schema, Report_Schema, Maximum_Path_Length, Default_Delay_Millis, Default_Capacity.
//! - Type leaves: Batch (+impl), Stage_Work, Plan (+impl), Report (+impl), Loop (+impl), Pump_Outcome enum.
//! - Function leaves: Skipped, Normalize, Map, Scenario_Outcomes, Invalidate_Changed, Prune_Verification_Cache, Invalidate_Plan, Prune_Plan, Run, Run_With.

pub mod Schema;

pub mod Report_Schema;

pub mod Maximum_Path_Length;

pub mod Default_Delay_Millis;

pub mod Default_Capacity;

pub mod Skipped;

pub mod Normalize;

pub mod Batch;

pub mod Stage_Work;

pub mod Plan;

pub mod Map;

pub mod Report;

pub mod Scenario_Outcomes;

pub mod Invalidate_Changed;

pub mod Prune_Verification_Cache;

pub mod Invalidate_Plan;

pub mod Prune_Plan;

pub mod Run;

pub mod Run_With;

pub mod Pump_Outcome;

pub mod Loop;

#[cfg(test)]
mod Tests;
