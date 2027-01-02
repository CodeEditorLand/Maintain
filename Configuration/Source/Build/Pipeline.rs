//! # Build::Pipeline: the one stage DAG/checkpoint orchestrator for build and regeneration
//!
//! ## Contract
//!
//! - `Stage`: the closed semantic stage set shared by the normal build
//!   (`Selection::Build`) and post-hold regeneration (`Selection::Regenerate`).
//!   Every stage has a stable kebab `ID()`/`Checkpoint_Key()`, human `Label`,
//!   source `Owner`, exact `Command`, expected `Green`/`Red` states, declared
//!   `Dependencies()`, declared `Inputs()`/`Outputs()` path selectors and
//!   `Owner_Inputs()` for its semantic owner digest. No second stage table
//!   exists: `Regenerate::Stage` and `Build::Driver::Derive` are thin adapters
//!   over this owner.
//! - Distinct-owner contract: `Build::Order` owns the producer/build-order
//!   graph (`Land.BuildOrder/1`) and the Export/Legacy procedure stage
//!   sequences derived from declared selectors; those procedure stage ids
//!   (`resolve`, `extract-facts`, `derive`, `compile`, `stage`, `build`,
//!   `package`, `verify`, `settle`, `prepare`, `execute`, `size`) are a
//!   separate namespace and never resolve through `Stage::From_ID`.
//!   `Stage::OrderCheck` calls `Build::Order::Check`, `Stage::Derivations` uses
//!   `Build::Order::Sort_Producers`, and `Order_Stages` delegates its
//!   topological sort to `Build::Order::Topological_Order`; no second semantic
//!   stage table exists.
//! - `Selection::Stages()` selects the DAG subset of one CLI surface: Build
//!   runs `OrderCheck -> Facts -> Codegen -> Derivations ->
//!   StateAuthorityPublish -> RegistryProjectionPublish -> Gate`; Regenerate
//!   runs `RestInspectFact -> OrderCheck -> Facts -> Codegen -> Derivations ->
//!   StateAuthorityPublish -> StoreCompact -> Gate -> Manual`. The five
//!   Regenerate CLI stages group those fine stages in `Regenerate::Stage`; the
//!   pre-Gate store compaction stays inside the `Maintain Gate` group, never a
//!   sixth stage.
//! - `Plan(Root, Selection)` / `Order_Stages(&[Stage])`: deterministic
//!   topological order over the selected stages using declaration order as the
//!   tie-break; an unselected dependency is ignored, a cycle is refused.
//! - `Affected(Root, Changed_Paths)`: matches root-relative changed paths
//!   against every stage's declared `Inputs()`/`Outputs()` selectors through
//!   `Ownership::Collect::Input_Matches`, closes over transitive dependents and
//!   returns the affected stages in DAG order.
//! - `Run` / `Run_Stages`: execute the plan with checkpoint/resume through
//!   `Regenerate::Checkpoint` (the shared `Validate::Incremental` pass-outcome
//!   ledger over `Hosted::Stage::Cache`). `Run_Full` / `Run_Stages_Full` (used
//!   by `--Full` / `--Release` adapters and full watch fallbacks) enter
//!   `Validate::Incremental::Bypass_Scope`, probe/record no checkpoint, run
//!   every selected stage body uncached and mark each ran outcome
//!   `Cache_Disabled`; the full run never narrows the selected stages. Each
//!   stage's four semantic digests (`Input`, `Owner`, `Generator`,
//!   `Configuration`) are computed from its owning semantic inputs
//!   (`Rest::Fact::Stage::Input_Digest`, `Gate::Stage::Input_Digest`,
//!   `Facts::Check::Store_Digest`, `StateAuthority` Deriver input keys,
//!   `Manual::Pages::Input_Digest`, the declared generator/derivation inputs
//!   and outputs, and the stage owner source tree), never from executable size,
//!   modification time or a binary stamp. Declared outputs are part of the
//!   input identity (`Declared_Outputs` state) so a missing or altered artifact
//!   misses and reruns instead of trusting a stale checkpoint. A current
//!   checkpoint resumes/skips the stage body; a successful body records its
//!   pass; a failed stage never records so a rerun resumes at the first
//!   incomplete or stale stage.
//! - `Run_With` / `Run_Stages_With`: the testable seam taking an explicit
//!   semantic digest function and stage-body closure; the production `Run` uses
//!   the real `Stage_Digests` and `Execute_Stage`.
//! - `Report` / `Stage_Outcome` / `Status`: one shared outcome shape for both
//!   surfaces (ran/resumed/failed, changed, cache decision and detail) plus
//!   `Report::Bypass` recording whether the run used the full/release bypass
//!   (also projected as `bypass` in JSON/JSONL and
//!   `Performance::Metrics::Pipeline::Row::Struct::Bypass`). Additive context
//!   fields: `Report::Verification_Prune` carries this run's
//!   verification-ledger prune summary when maintenance ran (full/release
//!   bypass and deferred-maintenance runs leave it `None`), and
//!   `Report::Impact` carries the Impact closure context when known (named
//!   `Selection` runs read the full closure from the one `Validate::Impact`
//!   owner; affected-subset runs stay `None` unless the caller attaches its
//!   closure with `With_Impact`). Both are projected additively as
//!   `verification_prune`/`impact` in JSON/JSONL and as
//!   `Performance::Metrics::Pipeline::Row::Struct::{Verification_Prune,
//!   Impact}`. `Report::Shard_Provenance` / `Report::Certificate_Outcomes`
//!   snapshot the additive `Provenance::Shard::Report_JSON` /
//!   `Validate::Certificate::Outcomes_JSON` projections at the run root (`None`
//!   -> JSON null when unavailable); JSON carries
//!   `shard_provenance`/`certificate_outcomes`, the `kind=savings` JSONL line
//!   carries both keys, and JSONL emits `kind=shard-provenance` and
//!   `kind=certificate-outcomes` lines when present; the same snapshots are
//!   projected additively as
//!   `Performance::Metrics::Pipeline::Row::Struct::{Shard_Provenance,
//!   Certificate_Outcomes}` (`None` -> null). `Report` remains the per-run
//!   stage-status owner; `Report::Cache_Savings` delegates to
//!   `Performance::Metrics::Stage::Outcome_Savings::Fn` (the shared
//!   `Stage::Cache_Counts::Struct` aggregation) and `Report::To_JSONL` uses
//!   `Performance::Metrics::Render::Line::Fn`, so no second savings or JSONL
//!   aggregation exists.
//! - `MUST` preserve every stage owner: the DAG calls the existing
//!   `Build::Order::Check`, `Facts::Rest::Run`, `Facts::Ensure::Auto_Gated`,
//!   `Codegen::Engine::All::Fn::Fn`, `Derivation::Catalog` emit,
//!   `StateAuthority::Publish`, `Registry::Projection::Publish`,
//!   `Store::Derived::Compact::Fn`, `Gate::Fn`,
//!   `Manual::Run::Fn`; it never
//!   reimplements a generator, gate or ledger.
//! - `MUST NOT` run on a dry run; `Regenerate::Run::Fn` prints the plan and
//!   returns before calling `Run`.
//! - After a successful real run (`Run`/`Run_Full`/`Run_Stages`/
//!   `Run_Stages_Full`) the DAG runs its verification maintenance (unless
//!   `Force` or deferred by `Run_Stages_Deferred`/`Run_Stages_Full_Deferred`)
//!   before building the report, then emits one best-effort
//!   `Performance::Metrics::Emit::Pipeline::Fn(Root, &Report)` snapshot of this
//!   run's stage status/cache/why rows and typed savings together with the
//!   stage ring, shared cache/compaction counters and execution lanes into the
//!   existing `performance/metrics-report` cache slot; an emit failure never
//!   fails or alters the returned `Report`.
//!
//! ## Limits
//!
//! - A stage whose semantic input digest is unavailable is uncacheable and
//!   always runs; the checkpoint is advisory local state in the shared stage
//!   cache and the stage owner's own output verification stays authoritative.
//! - `Affected` matches declared selectors, not a call-graph proof of what a
//!   stage reads at runtime.
//!
//! ## Hierarchy
//!
//! - `Stage`: the `Enum` semantic stage set with
//!   `All`/`Descriptor`/`From_ID`/`Inputs`/`Outputs`/`Container` method leaves
//!   and the `All_Stages` table.
//! - `StageDescriptor`: the descriptor row `Struct` and the
//!   `Descriptors::Const` table leaf; `StageRow` holds the Container body
//!   `Struct` and `BuildStageKind` Kind.
//! - `Selection`: the one macro-owned `Enum` selection table leaf generated by
//!   `Define_Pipeline_Selections` (Build/Regenerate labels and selected
//!   stages).
//! - `Status`, `Stage_Result`, `Stage_Outcome`: closed vocabulary and
//!   result/outcome types with their method leaves.
//! - `Report`: the run report `Struct` with its projection method leaves.
//! - `Graph`: descriptor validation, stage order, plan and affected selection
//!   (`Validate_Descriptors`, `Order_Stages`, `Plan`, `Affected` leaves).
//! - `Maintenance`: verification checkpoint retirement, prune and invalidation
//!   helpers.
//! - `Digest`: semantic stage and owner digest helpers, including
//!   `Stage_Digests`.
//! - `Execution`: run modes, profiles and `Execute_Stage`.
//!
//! Because: two hand-sequenced pipelines drift; one DAG with semantic stage
//! identities, checkpoint/resume, affected-stage selection and one outcome
//! report keeps Build and Regenerate equivalent and resumable.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Stage;

pub mod StageDescriptor;

pub mod StageRow;

pub mod Selection;

pub mod Status;

pub mod Stage_Result;

pub mod Stage_Outcome;

pub mod Report;

pub mod Digest;

pub mod Graph;

pub mod Maintenance;

pub mod Execution;

#[cfg(test)]
mod Tests;
