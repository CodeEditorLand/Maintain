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
//!   `Stage::OrderCheck` calls `Build::Order::Check`, `Stage::Derivations`
//!   uses `Build::Order::Sort_Producers`, and `Order_Stages` delegates its
//!   topological sort to `Build::Order::Topological_Order`; no second semantic
//!   stage table exists.
//! - `Selection::Stages()` selects the DAG subset of one CLI surface: Build
//!   runs `OrderCheck -> Facts -> Codegen -> Derivations ->
//!   StateAuthorityPublish -> Provenance -> RegistryProjectionPublish ->
//!   Integrality -> Gate`; Regenerate runs `RestInspectFact -> OrderCheck ->
//!   Facts -> Codegen -> Derivations -> StateAuthorityPublish -> Provenance ->
//!   StoreCompact -> Gate -> Implementation -> Manual`. The seven Regenerate
//!   CLI stages group those fine stages in `Regenerate::Stage`; the pre-Gate
//!   store compaction stays inside the `Maintain Gate` group, never an eighth
//!   stage.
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
//!   `Configuration`) are computed from its
//!   owning semantic inputs (`Rest::Fact::Stage::Input_Digest`,
//!   `Gate::Stage::Input_Digest`, `Facts::Check::Store_Digest`,
//!   `Provenance`/`StateAuthority` Deriver input keys,
//!   `Implementation::Declared::Input_Digest`, `Manual::Pages::Input_Digest`,
//!   the declared generator/derivation inputs and outputs, and the stage owner
//!   source tree), never from executable size, modification time or a binary
//!   stamp. Declared outputs are part of the input identity (`Declared_Outputs`
//!   state) so a missing or altered artifact misses and reruns instead of
//!   trusting a stale checkpoint. A current checkpoint resumes/skips the stage
//!   body; a successful body records its pass; a failed stage never records so
//!   a rerun resumes at the first incomplete or stale stage.
//! - `Run_With` / `Run_Stages_With`: the testable seam taking an explicit
//!   semantic digest function and stage-body closure; the production `Run` uses
//!   the real `Stage_Digests` and `Execute_Stage`.
//! - `Report` / `Stage_Outcome` / `Status`: one shared outcome shape for both
//!   surfaces (ran/resumed/failed, changed, cache decision and detail) plus
//!   `Report::Bypass` recording whether the run used the full/release bypass
//!   (also projected as `bypass` in JSON/JSONL and
//!   `Performance::Metrics::Pipeline_Row::Bypass`). Additive context fields:
//!   `Report::Verification_Prune` carries this run's verification-ledger prune
//!   summary when maintenance ran (full/release bypass and deferred-maintenance
//!   runs leave it `None`), and `Report::Impact` carries the Impact closure
//!   context when known (named `Selection` runs read the full closure from the
//!   one `Validate::Impact` owner; affected-subset runs stay `None` unless the
//!   caller attaches its closure with `With_Impact`). Both are projected
//!   additively as `verification_prune`/`impact` in JSON/JSONL and as
//!   `Performance::Metrics::Pipeline_Row::{Verification_Prune, Impact}`.
//!   `Report::Shard_Provenance` / `Report::Certificate_Outcomes` snapshot the
//!   additive `Provenance::Shard::Report_JSON` / `Validate::Certificate::Outcomes_JSON`
//!   projections at the run root (`None` -> JSON null when unavailable); JSON
//!   carries `shard_provenance`/`certificate_outcomes`, the `kind=savings`
//!   JSONL line carries both keys, and JSONL emits `kind=shard-provenance` and
//!   `kind=certificate-outcomes` lines when present; the same snapshots are
//!   projected additively as `Performance::Metrics::Pipeline_Row::{Shard_Provenance, Certificate_Outcomes}`
//!   (`None` -> null).
//!   `Report` remains the per-run stage-status owner; `Report::Cache_Savings`
//!   delegates to `Performance::Metrics::Stage_Outcome_Savings` (the shared
//!   `Stage_Cache_Counts` aggregation) and `Report::To_JSONL` uses
//!   `Performance::Metrics::JSONL_Line`, so no second savings or JSONL
//!   aggregation exists.
//! - `MUST` preserve every stage owner: the DAG calls the existing
//!   `Build::Order::Check`, `Facts::Rest::Run`, `Facts::Ensure::Auto_Gated`,
//!   `Codegen::Engine::All::Fn::Fn`, `Derivation::Catalog` emit,
//!   `StateAuthority::Publish`, `Provenance::Run::Fn`,
//!   `Registry::Projection::Publish`, `Build::Driver::Integrality::Fn`,
//!   `Store::Derived::Compact::Fn`, `Gate::Fn`,
//!   `Implementation::Derive::Write::Fn` and `Manual::Run::Fn`; it never
//!   reimplements a generator, gate or ledger.
//! - `MUST NOT` run on a dry run; `Regenerate::Run::Fn` prints the plan and
//!   returns before calling `Run`.
//! - After a successful real run (`Run`/`Run_Full`/`Run_Stages`/
//!   `Run_Stages_Full`) the DAG runs its verification maintenance (unless
//!   `Force` or deferred by `Run_Stages_Deferred`/`Run_Stages_Full_Deferred`)
//!   before building the report, then emits one best-effort
//!   `Performance::Metrics::Emit_Pipeline(Root, &Report)` snapshot
//!   of this run's stage status/cache/why rows and typed savings together with
//!   the stage ring, shared cache/compaction counters and execution lanes into
//!   the existing `performance/metrics-report` cache slot; an emit failure
//!   never fails or alters the returned `Report`.
//!
//! ## Limits
//!
//! - A stage whose semantic input digest is unavailable is uncacheable and
//!   always runs; the checkpoint is advisory local state in the shared stage
//!   cache and the stage owner's own output verification stays authoritative.
//! - `Affected` matches declared selectors, not a call-graph proof of what a
//!   stage reads at runtime.
//!
//! Because: two hand-sequenced pipelines drift; one DAG with semantic stage
//! identities, checkpoint/resume, affected-stage selection and one outcome
//! report keeps Build and Regenerate equivalent and resumable.

/// One semantic stage in the unified build/regeneration DAG.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
	/// Run `Rest Fact` and publish the typed fact rows.
	RestInspectFact,

	/// Validate producer/stage ordering before any emit.
	OrderCheck,

	/// Verify the Rest fact snapshot and auto-regenerate it when stale.
	Facts,

	/// Run every code generator in `Codegen::Engine::All`.
	Codegen,

	/// Emit every selected catalog derivation in producer order.
	Derivations,

	/// Publish the derived StateAuthority rows into `Target/Knowledge.redb`.
	StateAuthorityPublish,

	/// Write and publish the generated-artifact provenance ledger.
	Provenance,

	/// Publish the typed generation-registry rows into `Target/Knowledge.redb`.
	RegistryProjectionPublish,

	/// Static reachability check that the build graph reaches every owner.
	Integrality,

	/// Compact `Target/Knowledge.redb` as the pre-Gate settle.
	StoreCompact,

	/// Run the shared gate harness; every outcome must pass.
	Gate,

	/// Refresh the implementation-state ledger.
	Implementation,

	/// Refresh the generated build manual.
	Manual,
}

/// Every semantic stage in declaration order (the DAG tie-break order).
const All_Stages:&[Stage] = &[
	Stage::RestInspectFact,
	Stage::OrderCheck,
	Stage::Facts,
	Stage::Codegen,
	Stage::Derivations,
	Stage::StateAuthorityPublish,
	Stage::Provenance,
	Stage::RegistryProjectionPublish,
	Stage::Integrality,
	Stage::StoreCompact,
	Stage::Gate,
	Stage::Implementation,
	Stage::Manual,
];

/// The normal build pipeline's selected stage subset.
const Build_Stages:&[Stage] = &[
	Stage::OrderCheck,
	Stage::Facts,
	Stage::Codegen,
	Stage::Derivations,
	Stage::StateAuthorityPublish,
	Stage::Provenance,
	Stage::RegistryProjectionPublish,
	Stage::Integrality,
	Stage::Gate,
];

/// The post-hold regeneration pipeline's selected stage subset.
const Regenerate_Stages:&[Stage] = &[
	Stage::RestInspectFact,
	Stage::OrderCheck,
	Stage::Facts,
	Stage::Codegen,
	Stage::Derivations,
	Stage::StateAuthorityPublish,
	Stage::Provenance,
	Stage::StoreCompact,
	Stage::Gate,
	Stage::Implementation,
	Stage::Manual,
];

impl Stage {
	/// Every semantic stage in declaration order.
	pub const fn All() -> &'static [Stage] { All_Stages }

	/// Resolve one semantic stage id (`Stage::ID()`) to its DAG node.
	pub fn From_ID(ID:&str) -> Option<Self> {
		All_Stages.iter().copied().find(|Each| Each.ID() == ID)
	}

	/// Stable kebab semantic identifier, also the checkpoint slot key.
	pub const fn ID(&self) -> &'static str {
		match self {
			Self::RestInspectFact => "rest-inspect-fact",

			Self::OrderCheck => "order-check",

			Self::Facts => "facts",

			Self::Codegen => "codegen",

			Self::Derivations => "derivations",

			Self::StateAuthorityPublish => "state-authority-publish",

			Self::Provenance => "provenance",

			Self::RegistryProjectionPublish => "registry-projection-publish",

			Self::Integrality => "integrality",

			Self::StoreCompact => "store-compact",

			Self::Gate => "gate",

			Self::Implementation => "implementation",

			Self::Manual => "manual",
		}
	}

	/// Semantic checkpoint slot key in the shared verification ledger.
	pub const fn Checkpoint_Key(&self) -> &'static str { self.ID() }

	/// The human-readable stage label.
	pub const fn Label(&self) -> &'static str {
		match self {
			Self::RestInspectFact => "Rest Inspect Fact",

			Self::OrderCheck => "Maintain Build Order",

			Self::Facts => "Maintain Facts",

			Self::Codegen => "Maintain Codegen",

			Self::Derivations => "Maintain Derivations",

			Self::StateAuthorityPublish => "Maintain State Authority",

			Self::Provenance => "Maintain Provenance",

			Self::RegistryProjectionPublish => "Maintain Registry Projection",

			Self::Integrality => "Maintain Build Integrality",

			Self::StoreCompact => "Maintain Store Compact",

			Self::Gate => "Maintain Gate",

			Self::Implementation => "Maintain Implementation",

			Self::Manual => "Maintain Manual",
		}
	}

	/// The source owner that implements the stage.
	pub const fn Owner(&self) -> &'static str {
		match self {
			Self::RestInspectFact => {
				"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact.rs"
			},

			Self::OrderCheck => {
				"Element/Maintain/Configuration/Source/Build/Order.rs"
			},

			Self::Facts => {
				"Element/Maintain/Facts/Source/Ensure.rs"
			},

			Self::Codegen => {
				"Element/Maintain/Configuration/Source/Codegen/Engine/All/Fn.rs"
			},

			Self::Derivations => {
				"Element/Maintain/Configuration/Source/Derivation/Catalog.rs"
			},

			Self::StateAuthorityPublish => {
				"Element/Maintain/StateAuthority/Source/Library.rs"
			},

			Self::Provenance => {
				"Element/Maintain/Configuration/Source/Provenance/Run.rs"
			},

			Self::RegistryProjectionPublish => {
				"Element/Maintain/Configuration/Source/Registry/Projection.rs"
			},

			Self::Integrality => {
				"Element/Maintain/Configuration/Source/Build/Driver/Integrality.rs"
			},

			Self::StoreCompact => "Substrate/Store/Source/Derived/Compact.rs",

			Self::Gate => "Element/Maintain/Configuration/Source/Gate.rs",

			Self::Implementation => {
				"Element/Maintain/Implementation/Source/Implementation/Derive/Write.rs"
			},

			Self::Manual => {
				"Element/Maintain/Manual/Source/Run.rs"
			},
		}
	}

	/// The exact standalone command (or in-process owner call) for this stage.
	pub const fn Command(&self) -> &'static str {
		match self {
			Self::RestInspectFact => {
				"Element/Rest/Target/debug/Rest.exe Fact (working directory Element/Rest)"
			},

			Self::OrderCheck => "in-process: Build::Order::Check(<Root>)",

			Self::Facts => "in-process: Facts::Ensure::Auto_Gated(<Root>)",

			Self::Codegen => {
				"Target/debug/Maintain.exe Codegen <Operation> for every Codegen::Engine::All::Operations::Const entry, in order (no Codegen All spelling exists)"
			},

			Self::Derivations => "Target/debug/Maintain.exe Derivations Emit",

			Self::StateAuthorityPublish => {
				"in-process: StateAuthority::Publish(<Root>)"
			},

			Self::Provenance => "Target/debug/Maintain.exe Provenance",

			Self::RegistryProjectionPublish => {
				"in-process: Registry::Projection::Publish(<Root>)"
			},

			Self::Integrality => {
				"in-process: Build::Driver::Integrality::Fn(<Root>)"
			},

			Self::StoreCompact => {
				"in-process: Store::Derived::Compact::Fn(<Root>/Target/Knowledge.redb)"
			},

			Self::Gate => "Target/debug/Maintain.exe Gate",

			Self::Implementation => "Target/debug/Maintain.exe Implementation",

			Self::Manual => "Target/debug/Maintain.exe Manual",
		}
	}

	/// What a green result proves.
	pub const fn Green(&self) -> &'static str {
		match self {
			Self::RestInspectFact => {
				"exit 0; typed rows are published to Target/Knowledge.redb and Maintain Facts reports current"
			},

			Self::OrderCheck => {
				"producer and stage dependencies are acyclic and no blocking ownership finding remains"
			},

			Self::Facts => {
				"the Rest fact snapshot is current (auto-regenerated when stale)"
			},

			Self::Codegen => {
				"every generator exits 0 and Maintain Codegen <Operation> --Check reports no difference"
			},

			Self::Derivations => {
				"every domain emits or is current and Derivations Check prints derivations: current"
			},

			Self::StateAuthorityPublish => {
				"the DerivedStateAuthority rows are published and current"
			},

			Self::Provenance => {
				"exit 0; the provenance ledger is written and Provenance --Check has no findings"
			},

			Self::RegistryProjectionPublish => {
				"the DerivedGenerationRegistry rows are published and current"
			},

			Self::Integrality => {
				"every registered generator, catalog domain, gate row and validator is reachable from the normal build graph"
			},

			Self::StoreCompact => {
				"the Knowledge store is compacted (or absent: no-op) before Gate::Fn"
			},

			Self::Gate => {
				"pre-Gate settle compacts Target/Knowledge.redb through Store::Derived::Compact::Fn (absent store is a no-op), then every Gate::Fn outcome has Passed=true"
			},

			Self::Implementation => {
				"exit 0; the implementation ledger is written and Implementation --Check reports current"
			},

			Self::Manual => {
				"exit 0; the generated manual is written and Manual --Check reports current"
			},
		}
	}

	/// What a red result names.
	pub const fn Red(&self) -> &'static str {
		match self {
			Self::RestInspectFact => {
				"missing Rest binary, non-zero Rest Fact exit, or stale rows after the scan"
			},

			Self::OrderCheck => {
				"a producer or stage dependency cycle or an unowned generated input"
			},

			Self::Facts => {
				"stale facts after the ensure, missing Rest binary or failed Rest Fact run"
			},

			Self::Codegen => {
				"any generator refusal or Codegen --Check difference"
			},

			Self::Derivations => {
				"any domain Emit failure or stale/missing artifact"
			},

			Self::StateAuthorityPublish => {
				"StateAuthority derivation or publish failure"
			},

			Self::Provenance => "provenance write or derivation failure",

			Self::RegistryProjectionPublish => {
				"Registry projection publish failure"
			},

			Self::Integrality => {
				"one or more missing reachability links, named in the refusal"
			},

			Self::StoreCompact => {
				"compaction refusal for an existing Knowledge store"
			},

			Self::Gate => {
				"compaction refusal or any failed Gate outcome; the refusal names every failed outcome"
			},

			Self::Implementation => {
				"implementation derivation or write failure"
			},

			Self::Manual => {
				"manual render/write failure or Manual --Check difference"
			},
		}
	}

	/// One-based position in the semantic stage declaration order.
	pub fn Order(&self) -> u8 {
		All_Stages
			.iter()
			.position(|Each| Each == self)
			.map(|Index| Index as u8 + 1)
			.unwrap_or(0)
	}

	/// The semantic stages that must run before this one.
	pub const fn Dependencies(&self) -> &'static [Stage] {
		match self {
			Self::RestInspectFact => &[],

			Self::OrderCheck => &[],

			Self::Facts => &[Stage::OrderCheck],

			Self::Codegen => &[Stage::Facts],

			Self::Derivations => &[Stage::Codegen],

			Self::StateAuthorityPublish => &[Stage::Derivations],

			Self::Provenance => {
				&[Stage::Derivations, Stage::StateAuthorityPublish]
			},

			Self::RegistryProjectionPublish => &[Stage::Provenance],

			Self::Integrality => &[Stage::RegistryProjectionPublish],

			Self::StoreCompact => {
				&[Stage::Provenance, Stage::RegistryProjectionPublish]
			},

			Self::Gate => {
				&[Stage::StoreCompact, Stage::Integrality, Stage::Provenance]
			},

			Self::Implementation => &[Stage::Gate],

			Self::Manual => &[Stage::Implementation],
		}
	}

	/// Declared root-relative input selectors for affected-stage selection.
	pub const fn Inputs(&self) -> &'static [&'static str] {
		match self {
			Self::RestInspectFact => {
				&[
					"Dependency/Microsoft/Dependency/Editor/**",
					"Element/Rest/Configuration/Source/Fact/**",
					"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact/**",
				]
			},

			Self::OrderCheck => {
				&[
					"Element/Maintain/Configuration/Source/Registry.rs",
					"Element/Maintain/Configuration/Source/Registry/**",
					"Element/Maintain/GeneratorRegistry/Source/Library.rs",
					"Element/Maintain/Configuration/Source/Build/Order.rs",
					"Element/Maintain/Configuration/Source/Build/Order/**",
					"Element/Maintain/Configuration/Source/Ownership/**",
				]
			},

			Self::Facts => {
				&[
					"Dependency/Microsoft/Dependency/Editor/**",
					"Element/Rest/Configuration/Source/Fact/**",
					"Element/Maintain/Facts/Source/**",
				]
			},

			Self::Codegen => {
				&[
					"Element/Maintain/Configuration/Source/Codegen/**",
					"Element/Maintain/Generator/Source/**",
					"Element/Common/Configuration/Source/**",
					"Element/Mountain/Configuration/Source/**",
					"Target/Knowledge.redb",
				]
			},

			Self::Derivations => {
				&[
					"Element/Maintain/Configuration/Source/Derivation/**",
					"Element/Maintain/Configuration/Source/Registry.rs",
					"Element/Maintain/Configuration/Source/Registry/**",
					"Element/Maintain/GeneratorRegistry/Source/Library.rs",
					"Target/Knowledge.redb",
				]
			},

			Self::StateAuthorityPublish => {
				&[
					"Element/Maintain/StateAuthority/Source/Library.rs",
					"Element/Maintain/Configuration/Codegen/SkyBridgeAdaptersPolicy.json",
					"Element/Sky/Source/Function/Sky/Bridge/**",
					"Element/Wind/Source/IPC/SkyEvent.ts",
					"Target/Knowledge.redb",
				]
			},

			Self::Provenance => {
				&[
					"Element/Maintain/Configuration/Source/Provenance/**",
					"Element/Maintain/Generator/Source/Provenance/**",
					"Element/Maintain/Configuration/Source/Registry.rs",
					"Element/Maintain/Configuration/Source/Registry/**",
					"Element/Maintain/GeneratorRegistry/Source/Library.rs",
					"Target/Knowledge.redb",
				]
			},

			Self::RegistryProjectionPublish => {
				&[
					"Element/Maintain/Configuration/Source/Registry.rs",
					"Element/Maintain/Configuration/Source/Registry/**",
					"Element/Maintain/GeneratorRegistry/Source/Library.rs",
				]
			},

			Self::Integrality => {
				&[
					"Element/Maintain/Configuration/Source/Build/Driver/Integrality.rs",
					"Element/Maintain/Configuration/Source/Build/Pipeline.rs",
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
					"Element/Maintain/Configuration/Source/Validate/**",
					"Element/Maintain/ValidateModel/Source/**",
					"Element/Maintain/Configuration/Source/Registry.rs",
					"Element/Maintain/GeneratorRegistry/Source/Library.rs",
				]
			},

			Self::StoreCompact => &["Target/Knowledge.redb"],

			Self::Gate => {
				&[
					"Element/Maintain/Configuration/Source/Gate.rs",
					"Element/Maintain/Configuration/Source/Gate/**",
					"Element/Maintain/Configuration/Source/Validate/**",
					"Element/Maintain/ValidateModel/Source/**",
					"Element/Maintain/Configuration/Source/Provenance/**",
					"Element/Maintain/Configuration/Source/Registry.rs",
					"Element/Maintain/GeneratorRegistry/Source/Library.rs",
					"Target/Knowledge.redb",
				]
			},

			Self::Implementation => {
				&["Element/Maintain/Implementation/**", "Target/Knowledge.redb"]
			},

			Self::Manual => {
				&[
					"Element/Maintain/Manual/Source/**",
					"Element/Maintain/Configuration/Source/Manual/**",
					".config/land/profiles.toml",
					".vscode/land-config.json",
				]
			},
		}
	}

	/// Declared root-relative output selectors for affected-stage selection.
	pub const fn Outputs(&self) -> &'static [&'static str] {
		match self {
			Self::RestInspectFact
			| Self::Facts
			| Self::StateAuthorityPublish
			| Self::Provenance
			| Self::RegistryProjectionPublish
			| Self::StoreCompact
			| Self::Implementation => &["Target/Knowledge.redb"],

			Self::OrderCheck | Self::Integrality | Self::Gate => &[],

			Self::Codegen | Self::Derivations => {
				&[
					"Element/**/Generated/**",
					"Element/**/Source/Generated/**",
					".config/land/generated/**",
					"Target/Knowledge.redb",
				]
			},

			Self::Manual => &["Documentation/Manual/**"],
		}
	}

	/// Source paths whose content forms the stage owner's semantic identity.
	pub const fn Owner_Inputs(&self) -> &'static [&'static str] {
		match self {
			Self::RestInspectFact => {
				&[
					"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact.rs",
					"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact/Stage.rs",
					"Element/Rest/Configuration/Source/Fact",
				]
			},

			Self::OrderCheck => {
				&[
					"Element/Maintain/Configuration/Source/Build/Order.rs",
					"Element/Maintain/Configuration/Source/Build/Order",
					"Element/Maintain/Configuration/Source/Ownership",
				]
			},

			Self::Facts => {
				&[
					"Element/Maintain/Facts/Source/Ensure.rs",
					"Element/Maintain/Facts/Source/Rest.rs",
					"Element/Maintain/Facts/Source/Check.rs",
				]
			},

			Self::Codegen => {
				&[
					"Element/Maintain/Configuration/Source/Codegen/Engine/All/Fn.rs",
					"Element/Maintain/Configuration/Source/Codegen/Engine/All/Operations.rs",
					"Element/Maintain/Configuration/Source/Codegen/Engine/Run.rs",
				]
			},

			Self::Derivations => {
				&[
					"Element/Maintain/Configuration/Source/Derivation/Catalog.rs",
					"Element/Maintain/Configuration/Source/Build/Order.rs",
				]
			},

			Self::StateAuthorityPublish => {
				&["Element/Maintain/StateAuthority/Source/Library.rs"]
			},

			Self::Provenance => {
				&[
					"Element/Maintain/Configuration/Source/Provenance/Run.rs",
					"Element/Maintain/Configuration/Source/Provenance/Domain.rs",
					"Element/Maintain/Configuration/Source/Provenance/Manifest.rs",
				]
			},

			Self::RegistryProjectionPublish => {
				&[
					"Element/Maintain/Configuration/Source/Registry/Projection.rs",
				]
			},

			Self::Integrality => {
				&[
					"Element/Maintain/Configuration/Source/Build/Driver/Integrality.rs",
				]
			},

			Self::StoreCompact => {
				&["Substrate/Store/Source/Derived/Compact.rs"]
			},

			Self::Gate => {
				&[
					"Element/Maintain/Configuration/Source/Gate.rs",
					"Element/Maintain/Configuration/Source/Gate",
				]
			},

			Self::Implementation => {
				&[
					"Element/Maintain/Implementation/Source/Implementation/Derive/Write.rs",
					"Element/Maintain/Implementation/Source/Implementation/Declared.rs",
				]
			},

			Self::Manual => {
				&[
					"Element/Maintain/Manual/Source/Run.rs",
					"Element/Maintain/Manual/Source",
					"Element/Maintain/Configuration/Source/Manual/Catalog.rs",
					"Element/Maintain/Configuration/Source/Manual/Run.rs",
				]
			},
		}
	}

	/// Readable semantic generator identity (never a binary stamp).
	pub fn Generator(&self) -> String {
		match self {
			Self::RestInspectFact => {
				Rest::CLI::Run::Inspect::Fact::Stage::Stage_Generator()
			},

			Self::Provenance => crate::Provenance::Run::Stage_Generator(),

			Self::Gate => crate::Gate::Stage::Generator(),

			Self::Implementation => {
				format!(
					"{}@{}",
					::Implementation::Declared::Stage,
					::Implementation::Declared::Name
				)
			},

			_ => format!("Maintain.Pipeline.{}@1", self.ID()),
		}
	}
}

/// One CLI surface over the shared stage DAG.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
	/// The normal build's derive/gate stage subset.
	Build,

	/// The post-hold regeneration pipeline's stage subset.
	Regenerate,
}

impl Selection {
	/// Every selection in deterministic order.
	pub const fn All() -> [Self; 2] { [Self::Build, Self::Regenerate] }

	/// The pipeline word used in gate refusal messages.
	pub const fn Label(self) -> &'static str {
		match self {
			Self::Build => "build",

			Self::Regenerate => "regenerate",
		}
	}

	/// The selected semantic stages in declaration order.
	pub const fn Stages(self) -> &'static [Stage] {
		match self {
			Self::Build => Build_Stages,

			Self::Regenerate => Regenerate_Stages,
		}
	}
}

/// Status of one DAG stage in a run report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
	/// The stage body ran and succeeded.
	Ran,

	/// A current checkpoint skipped the stage body.
	Resumed,

	/// The stage body failed.
	Failed,
}

impl Status {
	/// Stable outcome spelling.
	pub const fn Label(&self) -> &'static str {
		match self {
			Self::Ran => "ran",

			Self::Resumed => "resumed",

			Self::Failed => "failed",
		}
	}
}

/// What one stage body reports on success.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stage_Result {
	/// Whether the stage changed any artifact or row.
	pub Changed:bool,

	/// Human-readable detail for the shared outcome report.
	pub Detail:String,
}

impl Stage_Result {
	/// One successful stage result.
	pub fn New(Changed:bool, Detail:impl Into<String>) -> Self {
		Stage_Result { Changed, Detail:Detail.into() }
	}
}

/// Shared outcome of one DAG stage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stage_Outcome {
	/// Semantic stage.
	pub Stage:Stage,

	/// Stable stage id (`Stage::ID()`).
	pub ID:String,

	/// Ran, resumed or failed.
	pub Status:Status,

	/// Checkpoint cache decision when the stage was probed.
	pub Cache:Option<Hosted::Stage::Cache_Status>,

	/// Checkpoint rebuild reason when the stage was probed.
	pub Why:Option<Hosted::Stage::Why_Rebuilt>,

	/// Whether the stage body changed anything.
	pub Changed:bool,

	/// Stage detail or checkpoint note.
	pub Detail:String,
}

/// Shared outcome report for one pipeline run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
	/// The selection that ran, when the run came from a named surface.
	pub Selection:Option<Selection>,

	/// One outcome per selected stage in execution order.
	pub Stages:Vec<Stage_Outcome>,

	/// Whether every selected stage passed.
	pub Passed:bool,

	/// Whether this run bypassed every checkpoint probe/record and nested
	/// verification cache (the `Run_Full` / `Run_Stages_Full` path used by
	/// `--Full` / `--Release` adapters); forced runs never resume a checkpoint
	/// and mark every ran stage `cache=uncached` / `why=cache-disabled`.
	pub Bypass:bool,

	/// Verification-ledger prune summary from this run's maintenance pass, when
	/// maintenance ran (`Run`/`Run_Stages` with `Force=false`); full/release
	/// bypass runs and deferred-maintenance callers (`Run_Stages_Deferred`)
	/// leave this `None` because they prune nothing here.
	pub Verification_Prune:Option<crate::Validate::Incremental::Prune_Report>,

	/// Impact closure context for this run, when known: named `Selection` runs
	/// carry the full closure from the one `Validate::Impact` owner;
	/// affected-subset runs (`Run_Stages`) leave this `None` unless the caller
	/// attaches its closure with `With_Impact`.
	pub Impact:Option<crate::Validate::Impact::Closure>,

	/// Additive `shard_provenance` report projection
	/// (`Provenance::Shard::Report_JSON`) snapshotted at the run root, when
	/// known; `None` projects as JSON null (unavailable telemetry).
	pub Shard_Provenance:Option<serde_json::Value>,

	/// Additive `certificate_outcomes` report projection
	/// (`Validate::Certificate::Outcomes_JSON`) snapshotted at the run root,
	/// when known; `None` projects as JSON null.
	pub Certificate_Outcomes:Option<serde_json::Value>,
}

impl Report {
	/// Outcomes whose stage body ran.
	pub fn Ran(&self) -> Vec<&Stage_Outcome> {
		self.Stages.iter().filter(|Each| Each.Status == Status::Ran).collect()
	}

	/// Outcomes skipped by a current checkpoint.
	pub fn Resumed(&self) -> Vec<&Stage_Outcome> {
		self.Stages
			.iter()
			.filter(|Each| Each.Status == Status::Resumed)
			.collect()
	}

	/// Outcomes whose stage body failed.
	pub fn Failed(&self) -> Vec<&Stage_Outcome> {
		self.Stages
			.iter()
			.filter(|Each| Each.Status == Status::Failed)
			.collect()
	}

	/// The outcome of one stage when it was selected.
	pub fn Outcome(&self, Node:Stage) -> Option<&Stage_Outcome> {
		self.Stages.iter().find(|Each| Each.Stage == Node)
	}

	/// Attach the Impact closure context supplied by the caller that selected
	/// this run; returns the updated report for chaining.
	pub fn With_Impact(mut self, Impact:crate::Validate::Impact::Closure) -> Self {
		self.Impact = Some(Impact);

		self
	}

	/// Attach a verification prune summary supplied by maintenance; returns the
	/// updated report for chaining.
	pub fn With_Verification_Prune(
		mut self,
		Prune:crate::Validate::Incremental::Prune_Report,
	) -> Self {
		self.Verification_Prune = Some(Prune);

		self
	}

	/// One-line outcome summary shared by both CLI adapters.
	pub fn Summary(&self) -> String {
		format!(
			"stages={} ran={} resumed={} failed={}",
			self.Stages.len(),
			self.Ran().len(),
			self.Resumed().len(),
			self.Failed().len()
		)
	}

	/// Cache reuse savings over this run: stage status counts and per-stage
	/// checkpoint cache decisions. Delegates to the one shared
	/// `Performance::Metrics::Stage_Outcome_Savings` aggregation.
	pub fn Cache_Savings(&self) -> serde_json::Value {
		let Rows:Vec<crate::Performance::Metrics::Stage_Outcome_Row> = self
			.Stages
			.iter()
			.map(|Each| crate::Performance::Metrics::Stage_Outcome_Row {
				Cache:Each.Cache,

				Ran:Each.Status == Status::Ran,

				Resumed:Each.Status == Status::Resumed,

				Failed:Each.Status == Status::Failed,
			})
			.collect();

		crate::Performance::Metrics::Stage_Outcome_Savings(&Rows)
	}

	/// Machine-readable projection of this report owner (`Build::Pipeline`
	/// stages, status, cache decision, rebuild reason and savings, plus additive
	/// `impact`/`verification_prune`/`shard_provenance`/`certificate_outcomes`
	/// context when present).
	pub fn To_JSON(&self) -> serde_json::Value {
		let Stages:Vec<serde_json::Value> = self
			.Stages
			.iter()
			.map(|Each| {
				serde_json::json!({
					"cache": Each.Cache.map(|Value| Value.As_Str()),
					"changed": Each.Changed,
					"detail": Each.Detail,
					"id": Each.ID,
					"stage": Each.Stage.ID(),
					"status": Each.Status.Label(),
					"why": Each.Why.map(|Value| Value.As_Str()),
				})
			})
			.collect();

		serde_json::json!({
			"bypass": self.Bypass,
			"certificate_outcomes": self.Certificate_Outcomes,
			"impact": self.Impact.as_ref().map(|Each| Each.To_JSON()),
			"passed": self.Passed,
			"savings": self.Cache_Savings(),
			"selection": self.Selection.map(|Each| Each.Label()),
			"shard_provenance": self.Shard_Provenance,
			"stages": Stages,
			"summary": self.Summary(),
			"verification_prune": self.Verification_Prune.as_ref().map(|Each| Each.To_JSON()),
		})
	}

	/// Canonical JSON lines for this report owner: one `kind=stage` line per
	/// stage outcome, one `kind=savings` line carrying savings plus additive
	/// `impact`/`verification_prune`/`shard_provenance`/`certificate_outcomes`
	/// context, then one `kind=shard-provenance` and one
	/// `kind=certificate-outcomes` line when the corresponding snapshot is
	/// present.
	pub fn To_JSONL(&self) -> String {
		let mut Out = String::new();

		for Stage in &self.Stages {
			let Value = serde_json::json!({
				"cache": Stage.Cache.map(|Value| Value.As_Str()),
				"changed": Stage.Changed,
				"detail": Stage.Detail,
				"id": Stage.ID,
				"kind": "stage",
				"stage": Stage.Stage.ID(),
				"status": Stage.Status.Label(),
				"why": Stage.Why.map(|Value| Value.As_Str()),
			});

			if let Some(Line) =
				crate::Performance::Metrics::JSONL_Line("stage", Value)
			{
				Out.push_str(&Line);

				Out.push('\n');
			}
		}

		let Savings = serde_json::json!({
			"bypass": self.Bypass,
			"certificate_outcomes": self.Certificate_Outcomes,
			"impact": self.Impact.as_ref().map(|Each| Each.To_JSON()),
			"savings": self.Cache_Savings(),
			"shard_provenance": self.Shard_Provenance,
			"summary": self.Summary(),
			"verification_prune": self.Verification_Prune.as_ref().map(|Each| Each.To_JSON()),
		});

		if let Some(Line) =
			crate::Performance::Metrics::JSONL_Line("savings", Savings)
		{
			Out.push_str(&Line);

			Out.push('\n');
		}

		if let Some(Shard) = &self.Shard_Provenance {
			if let Some(Line) = crate::Performance::Metrics::JSONL_Line(
				"shard-provenance",
				serde_json::json!({ "shard_provenance": Shard }),
			) {
				Out.push_str(&Line);

				Out.push('\n');
			}
		}

		if let Some(Certificate) = &self.Certificate_Outcomes {
			if let Some(Line) = crate::Performance::Metrics::JSONL_Line(
				"certificate-outcomes",
				serde_json::json!({ "certificate_outcomes": Certificate }),
			) {
				Out.push_str(&Line);

				Out.push('\n');
			}
		}

		Out
	}
}

/// Deterministic topological order of the selected stages; declaration order
/// is the tie-break and an unselected dependency is ignored. Delegates the
/// ordering primitive to `Build::Order::Topological_Order` (the build-ordering
/// owner); this owner keeps the semantic `Stage` set and declared dependencies.
pub fn Order_Stages(Selected:&[Stage]) -> Result<Vec<Stage>, String> {
	let mut Set:Vec<Stage> = Vec::new();

	for Node in Selected {
		if !Set.contains(Node) {
			Set.push(*Node);
		}
	}

	let Position = |Node:Stage| -> usize {
		All_Stages.iter().position(|Each| *Each == Node).unwrap_or(usize::MAX)
	};

	let Priority:Vec<usize> = Set.iter().map(|Each| Position(*Each)).collect();

	let Predecessors:Vec<Vec<usize>> = (0..Set.len())
		.map(|To_Index| {
			Set[To_Index]
				.Dependencies()
				.iter()
				.filter_map(|Dep| Set.iter().position(|Each| Each == Dep))
				.filter(|From_Index| *From_Index != To_Index)
				.collect()
		})
		.collect();

	let (Ordered_Indices, Cyclic_Indices) =
		crate::Build::Order::Topological_Order(&Predecessors, &Priority);

	if !Cyclic_Indices.is_empty() {
		let Cyclic:Vec<String> = Cyclic_Indices
			.iter()
			.map(|Index| Set[*Index].ID().to_string())
			.collect();

		return Err(format!(
			"build pipeline: stage dependency cycle among {}",
			Cyclic.join(", ")
		));
	}

	Ok(Ordered_Indices.into_iter().map(|Index| Set[Index]).collect())
}

/// The ordered selected stages of one CLI surface.
pub fn Plan(
	_Root:&Path,
	Selection_Kind:Selection,
) -> Result<Vec<Stage>, String> {
	Order_Stages(Selection_Kind.Stages())
}

/// Stages affected by the changed root-relative paths: changed producers plus
/// transitive dependents, in DAG order.
pub fn Affected(_Root:&Path, Changed:&[String]) -> Result<Vec<Stage>, String> {
	let mut Hit:Vec<Stage> = Vec::new();

	for Raw in Changed {
		let Path = Normalize_Path(Raw);

		if Path.is_empty() {
			continue;
		}

		for Node in All_Stages {
			let Matched = Node
				.Inputs()
				.iter()
				.chain(Node.Outputs().iter())
				.any(|Selector| Selector_Matches(Selector, &Path));

			if Matched && !Hit.contains(Node) {
				Hit.push(*Node);
			}
		}
	}

	loop {
		let mut Added = false;

		for Node in All_Stages {
			if Hit.contains(Node) {
				continue;
			}

			if Node.Dependencies().iter().any(|Dep| Hit.contains(Dep)) {
				Hit.push(*Node);

				Added = true;
			}
		}

		if !Added {
			break;
		}
	}

	Order_Stages(&Hit)
}

/// Whether one verification-ledger entry is a retired `maintain-regenerate`
/// checkpoint row whose name is not a current `Build::Pipeline::Stage::All()`
/// checkpoint key. Shared with the one generic maintenance prune so Pipeline,
/// Regenerate and Watch cycles all retire renamed stages in the same pass.
pub fn Retired_Checkpoint_Row(Entry:&Hosted::Cache::Entry::Entry) -> bool {
	Entry.Namespace == "maintain-regenerate"
		&& !Stage::All()
			.iter()
			.any(|Each| Each.Checkpoint_Key() == Entry.Name.as_str())
}

/// Prune the shared verification outcome ledger through its one generic owner
/// (`Test::Cache::Prune_Maintenance_Except`: removed test-suite paths, removed
/// manifest scenarios/certificates, retired shard rows and retired
/// `maintain-regenerate` stage checkpoint rows in one pass over every
/// verification namespace not owned by Gate or Validate
/// (`Generic_Prune_Excluded_Namespaces`); Gate-owned namespaces are pruned by
/// `Gate::Incremental::Prune_Owned` and Validate-owned namespaces by
/// `Validate::Prune_Ledger`), so `Regenerate::Run` needs no separate stage-id
/// prune and Validate rows are never pruned twice in one pipeline cycle.
pub fn Prune_Verification(Root:&Path) -> crate::Validate::Incremental::Prune_Report {
	crate::Test::Cache::Prune_Maintenance_Except(
		Root,
		crate::Validate::Incremental::Generic_Prune_Excluded_Namespaces,
		crate::Validate::Incremental::Maximum_Entries,
	)
}

/// Cross-owner verification and package-cache invalidation hook for callers
/// that know changed root-relative paths; unrelated paths return zero and
/// leave every cache entry intact. Returns the number of verification
/// entries evicted; package copy/stage markers are invalidated in the same
/// call through `Build::Package::Cache::Invalidate_Cross_Owner`.
pub fn Invalidate_Verification(Root:&Path, Changed:&[String]) -> usize {
	let _ = crate::Build::Package::Cache::Invalidate_Cross_Owner(Root, Changed);

	crate::Validate::Incremental::Invalidate_Cross_Owner(Root, Changed)
}

/// One direct pipeline run's verification cache maintenance: the shared generic
/// prune evicts stale/corrupt/excess rows in one pass; Full/Release `Force`
/// runs skip maintenance entirely to preserve uncached semantics. Ordinary
/// generated-output changes stay identity-keyed; cross-owner invalidation is
/// only driven by `Invalidate_Verification(Root, Changed)` with actual changed
/// paths. Returns the prune summary so the run report and metrics carry it.
fn Maintain_Verification(
	Root:&Path,
	Force:bool,
) -> Option<crate::Validate::Incremental::Prune_Report> {
	if Force {
		return None;
	}

	Some(Prune_Verification(Root))
}

/// Full Impact closure for a named `Selection` run, read from the one
/// `Validate::Impact` owner with the default full selection request (the same
/// closure `Regenerate::Run` reports at CLI level). A metadata/query refusal
/// leaves the optional report context empty instead of failing the run.
fn Selection_Impact(Root:&Path) -> Option<crate::Validate::Impact::Closure> {
	crate::Validate::Impact::Query_Request(
		Root,
		&crate::Validate::Select::Request::default(),
	)
	.ok()
	.map(|Query| Query.Closure())
}

/// Snapshot the additive shard-provenance and certificate-outcome report
/// projections at `Root`; an empty root leaves both unavailable (`None` -> JSON
/// null) instead of fabricating telemetry.
fn Report_Observability(
	Root:&Path,
) -> (Option<serde_json::Value>, Option<serde_json::Value>) {
	if Root.as_os_str().is_empty() {
		return (None, None);
	}

	(
		Some(crate::Provenance::Shard::Report_JSON(Root)),

		Some(crate::Validate::Certificate::Outcomes_JSON(Root)),
	)
}

/// Run one CLI surface with the real stage bodies and semantic checkpoints.
pub fn Run(Root:&Path, Selection_Kind:Selection) -> Result<Report, String> {
	Run_Mode(Root, Selection_Kind, false)
}

/// Run one CLI surface with every checkpoint cache bypassed (neither probed
/// nor recorded); the full stage set always runs and never narrows.
pub fn Run_Full(Root:&Path, Selection_Kind:Selection) -> Result<Report, String> {
	Run_Mode(Root, Selection_Kind, true)
}

fn Run_Mode(
	Root:&Path,
	Selection_Kind:Selection,
	Force:bool,
) -> Result<Report, String> {
	let Bypass = match Force {
		true => Some(crate::Validate::Incremental::Bypass_Scope::Enter()),

		false => None,
	};

	let Ordered = Plan(Root, Selection_Kind)?;

	let mut Outcomes:Vec<Stage_Outcome> = Vec::new();

	let mut Last_Group:Option<crate::Regenerate::Stage::Enum> = None;

	for Node in Ordered {
		if Selection_Kind == Selection::Regenerate {
			if let Some(Group) =
				crate::Regenerate::Stage::Enum::For_Pipeline_Stage(Node)
			{
				if Last_Group != Some(Group) {
					println!(
						"regenerate: [{}/{}] {}",
						Group.Order(),
						crate::Regenerate::Stage::Enum::All().len(),
						Group.Label()
					);

					Last_Group = Some(Group);
				}
			}
		}

		let Outcome =
			Run_One(Root, Node, &Stage_Digests, &mut |Node, Root| {
				Execute_Stage(Node, Root, Selection_Kind.Label())
			}, Force)?;

		Outcomes.push(Outcome);
	}

	if Selection_Kind == Selection::Regenerate {
		println!(
			"regenerate: all {} stages passed",
			crate::Regenerate::Stage::Enum::All().len()
		);
	}

	drop(Bypass);

	let Verification_Prune = Maintain_Verification(Root, Force);

	let (Shard_Provenance, Certificate_Outcomes) = Report_Observability(Root);

	let Report = Report {
		Selection:Some(Selection_Kind),

		Stages:Outcomes,

		Passed:true,

		Bypass:Force,

		Verification_Prune,

		Impact:Selection_Impact(Root),

		Shard_Provenance,

		Certificate_Outcomes,
	};

	let _ = crate::Performance::Metrics::Emit_Pipeline(Root, &Report);

	let _ = Hosted::Scan::Cache::Collect_After_Write(Root);

	Ok(Report)
}

/// Run an arbitrary affected-stage subset in DAG order with checkpoint/resume.
pub fn Run_Stages(Root:&Path, Stages:&[Stage]) -> Result<Report, String> {
	Run_Stages_Mode(Root, Stages, false, true)
}

/// Run an arbitrary stage subset with every checkpoint cache bypassed.
pub fn Run_Stages_Full(Root:&Path, Stages:&[Stage]) -> Result<Report, String> {
	Run_Stages_Mode(Root, Stages, true, true)
}

/// Run an arbitrary stage subset with checkpoint/resume and verification cache
/// maintenance deferred to the caller (Watch performs one combined
/// invalidation/prune pass after its scenario and test phases).
pub fn Run_Stages_Deferred(Root:&Path, Stages:&[Stage]) -> Result<Report, String> {
	Run_Stages_Mode(Root, Stages, false, false)
}

/// `Run_Stages_Full` with verification cache maintenance deferred to the
/// caller so a Watch cycle never prunes twice.
pub fn Run_Stages_Full_Deferred(Root:&Path, Stages:&[Stage]) -> Result<Report, String> {
	Run_Stages_Mode(Root, Stages, true, false)
}

fn Run_Stages_Mode(
	Root:&Path,
	Stages:&[Stage],
	Force:bool,
	Maintain:bool,
) -> Result<Report, String> {
	let Bypass = match Force {
		true => Some(crate::Validate::Incremental::Bypass_Scope::Enter()),

		false => None,
	};

	let Ordered = Order_Stages(Stages)?;

	let mut Outcomes:Vec<Stage_Outcome> = Vec::new();

	for Node in Ordered {
		let Outcome =
			Run_One(Root, Node, &Stage_Digests, &mut |Node, Root| {
				Execute_Stage(Node, Root, "pipeline")
			}, Force)?;

		Outcomes.push(Outcome);
	}

	drop(Bypass);

	let Verification_Prune = match Maintain {
		true => Maintain_Verification(Root, Force),

		false => None,
	};

	let (Shard_Provenance, Certificate_Outcomes) = Report_Observability(Root);

	let Report = Report {
		Selection:None,

		Stages:Outcomes,

		Passed:true,

		Bypass:Force,

		Verification_Prune,

		Impact:None,

		Shard_Provenance,

		Certificate_Outcomes,
	};

	let _ = crate::Performance::Metrics::Emit_Pipeline(Root, &Report);

	let _ = Hosted::Scan::Cache::Collect_After_Write(Root);

	Ok(Report)
}

/// Execute one selection with an explicit digest function and stage-body seam.
pub fn Run_With<D, F>(
	Root:&Path,

	Selection_Kind:Selection,

	Digests:D,

	Execute:F,
) -> Result<Report, String>
where
	D: Fn(&Path, Stage) -> Option<crate::Regenerate::Checkpoint::Digests>,
	F: FnMut(Stage, &Path) -> Result<Stage_Result, String>, {
	let Ordered = Plan(Root, Selection_Kind)?;

	Run_Plan(Root, Ordered, Some(Selection_Kind), Digests, Execute, false)
}

/// Execute one selection with an explicit digest function and stage-body seam,
/// bypassing every checkpoint probe and record.
pub fn Run_Full_With<D, F>(
	Root:&Path,

	Selection_Kind:Selection,

	Digests:D,

	Execute:F,
) -> Result<Report, String>
where
	D: Fn(&Path, Stage) -> Option<crate::Regenerate::Checkpoint::Digests>,
	F: FnMut(Stage, &Path) -> Result<Stage_Result, String>, {
	let Ordered = Plan(Root, Selection_Kind)?;

	Run_Plan(Root, Ordered, Some(Selection_Kind), Digests, Execute, true)
}

/// Execute an arbitrary stage subset with an explicit digest function and body
/// seam.
pub fn Run_Stages_With<D, F>(
	Root:&Path,

	Stages:&[Stage],

	Digests:D,

	Execute:F,
) -> Result<Report, String>
where
	D: Fn(&Path, Stage) -> Option<crate::Regenerate::Checkpoint::Digests>,
	F: FnMut(Stage, &Path) -> Result<Stage_Result, String>, {
	let Ordered = Order_Stages(Stages)?;

	Run_Plan(Root, Ordered, None, Digests, Execute, false)
}

/// Execute an arbitrary stage subset with an explicit digest function and body
/// seam, bypassing every checkpoint probe and record.
pub fn Run_Stages_Full_With<D, F>(
	Root:&Path,

	Stages:&[Stage],

	Digests:D,

	Execute:F,
) -> Result<Report, String>
where
	D: Fn(&Path, Stage) -> Option<crate::Regenerate::Checkpoint::Digests>,
	F: FnMut(Stage, &Path) -> Result<Stage_Result, String>, {
	let Ordered = Order_Stages(Stages)?;

	Run_Plan(Root, Ordered, None, Digests, Execute, true)
}

fn Run_Plan<D, F>(
	Root:&Path,

	Ordered:Vec<Stage>,

	Selection_Kind:Option<Selection>,

	Digests:D,

	mut Execute:F,

	Force:bool,
) -> Result<Report, String>
where
	D: Fn(&Path, Stage) -> Option<crate::Regenerate::Checkpoint::Digests>,
	F: FnMut(Stage, &Path) -> Result<Stage_Result, String>, {
	let _Bypass = match Force {
		true => Some(crate::Validate::Incremental::Bypass_Scope::Enter()),

		false => None,
	};

	let mut Outcomes:Vec<Stage_Outcome> = Vec::new();

	for Node in Ordered {
		let Outcome = Run_One(Root, Node, &Digests, &mut Execute, Force)?;

		Outcomes.push(Outcome);
	}

	let (Shard_Provenance, Certificate_Outcomes) = Report_Observability(Root);

	Ok(Report {
		Selection:Selection_Kind,

		Stages:Outcomes,

		Passed:true,

		Bypass:Force,

		Verification_Prune:None,

		Impact:None,

		Shard_Provenance,

		Certificate_Outcomes,
	})
}

fn Run_One<D, F>(
	Root:&Path,

	Node:Stage,

	Digests:&D,

	Execute:&mut F,

	Force:bool,
) -> Result<Stage_Outcome, String>
where
	D: Fn(&Path, Stage) -> Option<crate::Regenerate::Checkpoint::Digests>,
	F: FnMut(Stage, &Path) -> Result<Stage_Result, String>, {
	let Semantic = Digests(Root, Node);

	if !Force {
		if let Some(Checkpoint_Digests) = &Semantic {
			let Probe = crate::Regenerate::Checkpoint::Probe(
				Root,
				Node.Checkpoint_Key(),
				Checkpoint_Digests,
			);

			if Probe.Is_Hit() {
				return Ok(Stage_Outcome {
					Stage:Node,
					ID:Node.ID().to_string(),
					Status:Status::Resumed,
					Cache:Some(Probe.Cache()),
					Why:Some(Probe.Why()),
					Changed:false,
					Detail:String::from("checkpoint current"),
				});
			}
		}
	}

	match Execute(Node, Root) {
		Ok(Result) => {
			if !Force {
				if let Some(Checkpoint_Digests) = &Semantic {
					let _ = crate::Regenerate::Checkpoint::Record(
						Root,
						Node.Checkpoint_Key(),
						Checkpoint_Digests,
					);
				}
			}

			Ok(Stage_Outcome {
				Stage:Node,
				ID:Node.ID().to_string(),
				Status:Status::Ran,
				Cache:match Force {
					true => Some(Hosted::Stage::Cache_Status::Uncached),

					false => None,
				},
				Why:match Force {
					true => Some(Hosted::Stage::Why_Rebuilt::Cache_Disabled),

					false => None,
				},
				Changed:Result.Changed,
				Detail:Result.Detail,
			})
		},

		Err(Why) => Err(Why),
	}
}

fn Reason(Why:Generator::Runtime::Error::Enum) -> String {
	match Why {
		::Generator::Runtime::Error::Enum::Refused(Text) => Text,

		Other => Other.to_string(),
	}
}

fn Normalize_Path(Raw:&str) -> String {
	let mut Text = Hosted::Path::Slash::Fn(Raw.trim());

	while let Some(Rest) = Text.strip_prefix("./") {
		Text = Rest.to_string();
	}

	Text.trim_start_matches('/').trim_end_matches('/').to_string()
}

fn Selector_Matches(Selector:&str, Path:&str) -> bool {
	let Selector = Hosted::Path::Slash::Fn(Selector.trim());

	if Selector.is_empty() || Path.is_empty() {
		return false;
	}

	if Selector == Path {
		return true;
	}

	if let Some(Prefix) = Selector.strip_suffix("/**") {
		if Path == Prefix || Path.starts_with(&format!("{Prefix}/")) {
			return true;
		}
	}

	if let Some(Prefix) = Selector.strip_suffix("/*") {
		if let Some(Rest) = Path.strip_prefix(&format!("{Prefix}/")) {
			if !Rest.contains('/') {
				return true;
			}
		}
	}

	if Selector.contains('*')
		&& crate::Ownership::Collect::Input_Matches(&Selector, Path)
	{
		return true;
	}

	if Path.contains('*')
		&& crate::Ownership::Collect::Input_Matches(Path, &Selector)
	{
		return true;
	}

	false
}

fn Derivation_Selected(Entry:&crate::Derivation::Catalog::Entry) -> bool {
	Entry.ID != "Maintain.Provenance"
		&& (Entry.Ledger.Policy != "BuildOnly"
			|| Entry
				.Ledger
				.Outputs
				.iter()
				.any(|Output| Output.starts_with("Target/Knowledge.redb#")))
}

fn Gate_Row_Inputs_Digest(Root:&Path, Name:&str, Fallback:&[&str]) -> String {
	if let Some(Row) = crate::Registry::Derivation_Gates()
		.iter()
		.find(|Each| Each.Name == Name)
	{
		let Declared:Vec<&str> =
			Row.Inputs.iter().map(|Each| Each.Value).collect();

		if !Declared.is_empty() {
			return ::Generator::Provenance::Digest::Declared_Inputs_Digest(
				Root, &Declared,
			);
		}
	}

	::Generator::Provenance::Digest::Declared_Inputs_Digest(Root, Fallback)
}

fn Ledger_Inputs_Digest(Root:&Path, ID:&str, Fallback:&[&str]) -> String {
	for Row in ::GeneratorRegistry::Derivations() {
		if Row.Ledger.ID == ID {
			return ::Generator::Provenance::Digest::Declared_Inputs_Digest(
				Root,
				Row.Ledger.Inputs,
			);
		}
	}

	for Row in ::GeneratorRegistry::Generators() {
		if Row.ID == ID {
			return ::Generator::Provenance::Digest::Declared_Inputs_Digest(
				Root, Row.Inputs,
			);
		}
	}

	for Row in ::GeneratorRegistry::Other_Artifacts() {
		if Row.Ledger.ID == ID {
			return ::Generator::Provenance::Digest::Declared_Inputs_Digest(
				Root,
				Row.Ledger.Inputs,
			);
		}
	}

	::Generator::Provenance::Digest::Declared_Inputs_Digest(Root, Fallback)
}

fn Declared_Output_State(Root:&Path, Outputs:&[&str]) -> String {
	let Rows = ::Generator::Provenance::Digest::Declared_Outputs(Root, Outputs);

	Hosted::Stage::Cache::Digest_Outputs(&Rows)
}

fn Ledger_Outputs_Digest(Root:&Path, ID:&str, Fallback:&[&str]) -> String {
	for Row in ::GeneratorRegistry::Derivations() {
		if Row.Ledger.ID == ID {
			return Declared_Output_State(Root, Row.Ledger.Outputs);
		}
	}

	for Row in ::GeneratorRegistry::Generators() {
		if Row.ID == ID {
			return Declared_Output_State(Root, Row.Outputs);
		}
	}

	for Row in ::GeneratorRegistry::Other_Artifacts() {
		if Row.Ledger.ID == ID {
			return Declared_Output_State(Root, Row.Ledger.Outputs);
		}
	}

	Declared_Output_State(Root, Fallback)
}

fn Combine(Parts:&[&str]) -> String { Hosted::Stage::Digest_Parts(Parts) }

fn Codegen_Inputs_Digest(Root:&Path) -> String {
	let mut Parts:Vec<String> =
		vec![String::from("land.build-pipeline-codegen/1")];

	for (Name, Operation) in crate::Codegen::Engine::All::Operations::Const {
		let mut Digest = String::from("unregistered");

		if let Some(Row) = crate::Registry::Find_Codegen(*Operation) {
			if let Some(Generator) = ::GeneratorRegistry::Generators()
				.iter()
				.find(|Each| Each.ID == crate::Registry::Ledger_ID(Row))
			{
				let Input =
					::Generator::Provenance::Digest::Declared_Inputs_Digest(
						Root,
						Generator.Inputs,
					);

				let Outputs = ::Generator::Provenance::Digest::Declared_Outputs(
					Root,
					Generator.Outputs,
				);

				let Output = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

				Digest = format!(
					"{}@{}:{}:{}",
					Generator.ID, Generator.Version, Input, Output
				);
			}
		}

		Parts.push(format!("{Name}\t{Digest}"));
	}

	let Refs:Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

fn Derivations_Inputs_Digest(Root:&Path) -> String {
	let mut Parts:Vec<String> =
		vec![String::from("land.build-pipeline-derivations/1")];

	for Entry in crate::Derivation::Catalog::All() {
		if !Derivation_Selected(&Entry) {
			continue;
		}

		let Input = ::Generator::Provenance::Digest::Declared_Inputs_Digest(
			Root,
			Entry.Ledger.Inputs,
		);

		let Outputs = ::Generator::Provenance::Digest::Declared_Outputs(
			Root,
			Entry.Ledger.Outputs,
		);

		let Output = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

		Parts.push(format!(
			"{}@{}\t{}\t{}",
			Entry.ID, Entry.Version, Input, Output
		));
	}

	let Refs:Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

fn StateAuthority_Inputs_Digest(Root:&Path) -> Option<String> {
	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<::StateAuthority::Domain>(
			&::StateAuthority::Input::New(Root),
		)
		.ok()?;

	let Output = Ledger_Outputs_Digest(
		Root,
		"Maintain.StateAuthority",
		&[
			"Target/Knowledge.redb#DerivedStateAuthority",
			::StateAuthority::TS_Artifact,
		],
	);

	Some(Combine(&[&Key.0, &Output]))
}

fn Provenance_Inputs_Digest(Root:&Path) -> Option<String> {
	let Input = crate::Provenance::Domain::Input { Root:Root.to_path_buf() };

	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<crate::Provenance::Domain::Domain>(&Input)
		.ok()?;

	let Ledger = Ledger_Outputs_Digest(
		Root,
		"Maintain.Provenance",
		&["Target/Knowledge.redb#DerivedProvenanceLedger"],
	);

	let Registry = Ledger_Outputs_Digest(
		Root,
		"Maintain.Registry",
		&["Target/Knowledge.redb#DerivedGenerationRegistry"],
	);

	Some(Combine(&[&Key.0, &Ledger, &Registry]))
}

fn Manual_Inputs_Digest(Root:&Path) -> Option<String> {
	let Catalog = crate::Manual::Catalog::Fn(Root).ok()?;

	let Catalog_JSON = ::Manual::JSON::Fn(&Catalog).ok()?;

	let Input =
		::Manual::Pages::Input_Digest(&Catalog, &Catalog_JSON).ok()?;

	let Output = Declared_Output_State(Root, &[::Manual::Paths::Root]);

	Some(Combine(&[&Input, &Output]))
}

fn Owner_Digest(Root:&Path, Node:Stage) -> String {
	let mut Declared:Vec<&str> =
		vec!["Element/Maintain/Configuration/Source/Build/Pipeline.rs"];

	Declared.extend_from_slice(Node.Owner_Inputs());

	::Generator::Provenance::Digest::Declared_Inputs_Digest(Root, &Declared)
}

fn Stage_Digests(
	Root:&Path,
	Node:Stage,
) -> Option<crate::Regenerate::Checkpoint::Digests> {
	let Input = match Node {
		Stage::RestInspectFact | Stage::Facts => {
			let Input =
				Rest::CLI::Run::Inspect::Fact::Stage::Input_Digest(Root);

			let State =
				Rest::CLI::Run::Inspect::Fact::Stage::State_Digest(Root)
					.unwrap_or_else(|| String::from("missing"));

			Combine(&[&Input, &State])
		},

		Stage::OrderCheck => {
			Gate_Row_Inputs_Digest(
				Root,
				"BuildOrderCheck",
				&[
					"Element/Maintain/Configuration/Source/Build/Order.rs",
					"Element/Maintain/Configuration/Source/Build/Order",
					"Element/Maintain/Configuration/Source/Registry.rs",
					"Element/Maintain/GeneratorRegistry/Source/Library.rs",
				],
			)
		},

		Stage::Codegen => Codegen_Inputs_Digest(Root),

		Stage::Derivations => Derivations_Inputs_Digest(Root),

		Stage::StateAuthorityPublish => StateAuthority_Inputs_Digest(Root)?,

		Stage::Provenance => Provenance_Inputs_Digest(Root)?,

		Stage::RegistryProjectionPublish => {
			let Input = Ledger_Inputs_Digest(
				Root,
				"Maintain.Registry",
				&[
					"Element/Maintain/Configuration/Source/Registry.rs",
					"Element/Maintain/Configuration/Source/Registry",
					"Element/Maintain/GeneratorRegistry/Source/Library.rs",
				],
			);

			let Output = Ledger_Outputs_Digest(
				Root,
				"Maintain.Registry",
				&["Target/Knowledge.redb#DerivedGenerationRegistry"],
			);

			Combine(&[&Input, &Output])
		},

		Stage::Integrality => {
			Gate_Row_Inputs_Digest(
				Root,
				"BuildIntegralityCheck",
				&[
					"Element/Maintain/Configuration/Source/Build/Driver/Integrality.rs",
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
					"Element/Maintain/Configuration/Source/Registry.rs",
					"Element/Maintain/GeneratorRegistry/Source/Library.rs",
				],
			)
		},

		Stage::StoreCompact => ::Facts::Check::Store_Digest(Root),

		Stage::Gate => crate::Gate::Stage::Input_Digest(Root),

		Stage::Implementation => {
			let Input =
				::Implementation::Declared::Input_Digest(Root, &[]).ok()?;

			let Output = Declared_Output_State(
				Root,
				&[::Implementation::Declared::Output],
			);

			Combine(&[&Input, &Output])
		},

		Stage::Manual => Manual_Inputs_Digest(Root)?,
	};

	let Owner = Owner_Digest(Root, Node);

	let Generator = Node.Generator();

	let Configuration = crate::Regenerate::Checkpoint::Configuration_Digest(
		Node.Checkpoint_Key(),
		&[("stage", Node.ID()), ("schema", "land.build-pipeline/1")],
	);

	Some(crate::Regenerate::Checkpoint::Digests::New(
		&Input,
		&Owner,
		&Generator,
		&Configuration,
	))
}

fn Execute_Stage(
	Root:&Path,
	Node:Stage,
	Mode:&str,
) -> Result<Stage_Result, String> {
	match Node {
		Stage::RestInspectFact => {
			::Facts::Rest::Run(Root)?;

			Ok(Stage_Result::New(false, "fact rows published"))
		},

		Stage::OrderCheck => {
			crate::Build::Order::Check(Root)?;

			Ok(Stage_Result::New(false, "build order accepted"))
		},

		Stage::Facts => {
			let Outcome = ::Facts::Ensure::Auto_Gated(Root)?;

			Ok(Stage_Result::New(Outcome.Regenerated, "facts current"))
		},

		Stage::Codegen => {
			let Changed = crate::Codegen::Engine::All::Fn::Fn(Root, false)
				.map_err(Reason)?;

			for Name in &Changed {
				println!("derived\t{Name}\tchanged");
			}

			Ok(Stage_Result::New(!Changed.is_empty(), "codegen complete"))
		},

		Stage::Derivations => {
			let Order = crate::Build::Order::Check(Root)?;

			let Machine = crate::Derivation::Catalog::Shared_Machine();

			let Entries:Vec<crate::Derivation::Catalog::Entry> =
				crate::Derivation::Catalog::All()
					.into_iter()
					.filter(Derivation_Selected)
					.collect();

			let Preferred:Vec<String> =
				Entries.iter().map(|Each| Each.ID.to_string()).collect();

			let mut Changed = false;

			for ID in crate::Build::Order::Sort_Producers(&Order, &Preferred) {
				if let Some(Entry) =
					Entries.iter().find(|Each| Each.ID == ID.as_str())
				{
					let Emitted = (Entry.Emit)(Machine, Root)
						.map_err(|Why| format!("{}: {Why}", Entry.ID))?;

					for Each in Emitted {
						if Each.Changed {
							Changed = true;

							println!(
								"derived\t{}\tchanged\t{}",
								Entry.ID,
								Each.Path.display()
							);
						}
					}
				}
			}

			Ok(Stage_Result::New(Changed, "catalog domains emitted"))
		},

		Stage::StateAuthorityPublish => {
			let Changed = ::StateAuthority::Publish(Root)
				.map_err(|Why| format!("Maintain.StateAuthority: {Why}"))?;

			Ok(Stage_Result::New(Changed > 0, "state authority published"))
		},

		Stage::Provenance => {
			let Outcome = crate::Provenance::Run::Fn(Root, false)?;

			if Mode == "regenerate" {
				println!("provenance: changed={}", Outcome.Changed);
			}

			Ok(Stage_Result::New(Outcome.Changed, "provenance published"))
		},

		Stage::RegistryProjectionPublish => {
			let Changed = crate::Registry::Projection::Publish(Root)
				.map_err(|Why| format!("Maintain.Registry: {Why}"))?;

			Ok(Stage_Result::New(Changed, "registry projection published"))
		},

		Stage::Integrality => {
			crate::Build::Driver::Integrality::Fn(Root)?;

			Ok(Stage_Result::New(false, "build integrality accepted"))
		},

		Stage::StoreCompact => {
			let Store_Path =
				Root.join(Common::Profile::Layout::Build::StoreFile::Const);

			let Compacted = if Store_Path.is_file() {
				Store::Derived::Compact::Fn(&Store_Path)?
			} else {
				false
			};

			println!(
				"compact: {}",
				if Compacted { "compacted" } else { "no-op" }
			);

			Ok(Stage_Result::New(Compacted, "store settle complete"))
		},

		Stage::Gate => {
			let mut Failed:Vec<String> = Vec::new();

			for Outcome in crate::Gate::Fn() {
				if !Outcome.Passed {
					Failed
						.push(format!("{}: {}", Outcome.Name, Outcome.Detail));
				}
			}

			if !Failed.is_empty() {
				return Err(format!(
					"{Mode} gate failed: {}",
					Failed.join("; ")
				));
			}

			if Mode == "regenerate" {
				println!("gate: all outcomes passed");
			}

			Ok(Stage_Result::New(false, "gate passed"))
		},

		Stage::Implementation => {
			::Implementation::Derive::Write::Fn(Root, &[])?;

			if Mode == "regenerate" {
				println!("implementation: updated");
			}

			Ok(Stage_Result::New(false, "implementation updated"))
		},

		Stage::Manual => {
			let Changed = crate::Manual::Run::Fn(Root, false, false)?;

			if Mode == "regenerate" {
				println!("manual: changed={Changed}");
			}

			Ok(Stage_Result::New(Changed, "manual written"))
		},
	}
}

#[cfg(test)]
mod Tests;

use std::path::Path;
