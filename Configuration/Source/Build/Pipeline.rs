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
//!   `Configuration`) are computed from its owning semantic inputs
//!   (`Rest::Fact::Stage::Input_Digest`, `Gate::Stage::Input_Digest`,
//!   `Facts::Check::Store_Digest`, `Provenance`/`StateAuthority` Deriver input
//!   keys, `Implementation::Declared::Input_Digest`,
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
const All_Stages: &[Stage] = &[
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
const Build_Stages: &[Stage] = &[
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
const Regenerate_Stages: &[Stage] = &[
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

/// One semantic build stage descriptor row: the single authored table for
/// every Stage accessor (ID, Label, Owner, Command, Green, Red, Dependencies,
/// Inputs, Outputs, Owner_Inputs). One row per stage in declaration order; the
/// accessors only read this table, so adding a stage is one row plus one
/// Stage variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StageDescriptor {
	/// The stage this row describes.
	pub Stage: Stage,

	/// Stable kebab semantic identifier, also the checkpoint slot key.
	pub ID: &'static str,

	/// The human-readable stage label.
	pub Label: &'static str,

	/// The source owner that implements the stage.
	pub Owner: &'static str,

	/// The exact standalone command (or in-process owner call) for this stage.
	pub Command: &'static str,

	/// What a green result proves.
	pub Green: &'static str,

	/// What a red result names.
	pub Red: &'static str,

	/// The semantic stages that must run before this one.
	pub Dependencies: &'static [Stage],

	/// Declared root-relative input selectors for affected-stage selection.
	pub Inputs: &'static [&'static str],

	/// Declared root-relative output selectors for affected-stage selection.
	pub Outputs: &'static [&'static str],

	/// Source paths whose content forms the stage owner's semantic identity.
	pub Owner_Inputs: &'static [&'static str],
}

/// The one authored semantic stage descriptor table, in declaration order.
const Stage_Descriptors: &[StageDescriptor] = &[
	StageDescriptor {
		Stage: Stage::RestInspectFact,

		ID: "rest-inspect-fact",

		Label: "Rest Inspect Fact",

		Owner: "Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact.rs",

		Command: "Element/Rest/Target/debug/Rest.exe Fact (working directory Element/Rest)",

		Green: "exit 0; typed rows are published to Target/Knowledge.redb and Maintain Facts reports current",

		Red: "missing Rest binary, non-zero Rest Fact exit, or stale rows after the scan",

		Dependencies: &[],

		Inputs: &[
			"Dependency/Microsoft/Dependency/Editor/**",
			"Element/Rest/Configuration/Source/Fact/**",
			"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact/**",
		],

		Outputs: &["Target/Knowledge.redb"],

		Owner_Inputs: &[
			"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact.rs",
			"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact/Stage.rs",
			"Element/Rest/Configuration/Source/Fact",
		],
	},
	StageDescriptor {
		Stage: Stage::OrderCheck,

		ID: "order-check",

		Label: "Maintain Build Order",

		Owner: "Element/Maintain/Configuration/Source/Build/Order.rs",

		Command: "in-process: Build::Order::Check(<Root>)",

		Green: "producer and stage dependencies are acyclic and no blocking ownership finding remains",

		Red: "a producer or stage dependency cycle or an unowned generated input",

		Dependencies: &[],

		Inputs: &[
			"Element/Maintain/Configuration/Source/Registry.rs",
			"Element/Maintain/Configuration/Source/Registry/**",
			"Element/Maintain/GeneratorRegistry/Source",
			"Element/Maintain/Configuration/Source/Build/Order.rs",
			"Element/Maintain/Configuration/Source/Build/Order/**",
			"Element/Maintain/Configuration/Source/Ownership/**",
		],

		Outputs: &[],

		Owner_Inputs: &[
			"Element/Maintain/Configuration/Source/Build/Order.rs",
			"Element/Maintain/Configuration/Source/Build/Order",
			"Element/Maintain/Configuration/Source/Ownership",
		],
	},
	StageDescriptor {
		Stage: Stage::Facts,

		ID: "facts",

		Label: "Maintain Facts",

		Owner: "Element/Maintain/Facts/Source/Ensure.rs",

		Command: "in-process: Facts::Ensure::Auto_Gated(<Root>)",

		Green: "the Rest fact snapshot is current (auto-regenerated when stale)",

		Red: "stale facts after the ensure, missing Rest binary or failed Rest Fact run",

		Dependencies: &[Stage::OrderCheck],

		Inputs: &[
			"Dependency/Microsoft/Dependency/Editor/**",
			"Element/Rest/Configuration/Source/Fact/**",
			"Element/Maintain/Facts/Source/**",
		],

		Outputs: &["Target/Knowledge.redb"],

		Owner_Inputs: &[
			"Element/Maintain/Facts/Source/Ensure.rs",
			"Element/Maintain/Facts/Source/Rest.rs",
			"Element/Maintain/Facts/Source/Check.rs",
		],
	},
	StageDescriptor {
		Stage: Stage::Codegen,

		ID: "codegen",

		Label: "Maintain Codegen",

		Owner: "Element/Maintain/Configuration/Source/Codegen/Engine/All/Fn.rs",

		Command: "Target/debug/Maintain.exe Codegen <Operation> for every Codegen::Engine::All::Operations::Const entry, in order (no Codegen All spelling exists)",

		Green: "every generator exits 0 and Maintain Codegen <Operation> --Check reports no difference",

		Red: "any generator refusal or Codegen --Check difference",

		Dependencies: &[Stage::Facts],

		Inputs: &[
			"Element/Maintain/Configuration/Source/Codegen/**",
			"Element/Maintain/Generator/Source/**",
			"Element/Common/Configuration/Source/**",
			"Element/Mountain/Configuration/Source/**",
			"Target/Knowledge.redb",
		],

		Outputs: &[
			"Element/**/Generated/**",
			"Element/**/Source/Generated/**",
			".config/land/generated/**",
			"Target/Knowledge.redb",
		],

		Owner_Inputs: &[
			"Element/Maintain/Configuration/Source/Codegen/Engine/All/Fn.rs",
			"Element/Maintain/Configuration/Source/Codegen/Engine/All/Operations.rs",
			"Element/Maintain/Configuration/Source/Codegen/Engine/Run.rs",
		],
	},
	StageDescriptor {
		Stage: Stage::Derivations,

		ID: "derivations",

		Label: "Maintain Derivations",

		Owner: "Element/Maintain/Configuration/Source/Derivation/Catalog.rs",

		Command: "Target/debug/Maintain.exe Derivations Emit",

		Green: "every domain emits or is current and Derivations Check prints derivations: current",

		Red: "any domain Emit failure or stale/missing artifact",

		Dependencies: &[Stage::Codegen],

		Inputs: &[
			"Element/Maintain/Configuration/Source/Derivation/**",
			"Element/Maintain/Configuration/Source/Registry.rs",
			"Element/Maintain/Configuration/Source/Registry/**",
			"Element/Maintain/GeneratorRegistry/Source",
			"Target/Knowledge.redb",
		],

		Outputs: &[
			"Element/**/Generated/**",
			"Element/**/Source/Generated/**",
			".config/land/generated/**",
			"Target/Knowledge.redb",
		],

		Owner_Inputs: &[
			"Element/Maintain/Configuration/Source/Derivation/Catalog.rs",
			"Element/Maintain/Configuration/Source/Build/Order.rs",
		],
	},
	StageDescriptor {
		Stage: Stage::StateAuthorityPublish,

		ID: "state-authority-publish",

		Label: "Maintain State Authority",

		Owner: "Element/Maintain/StateAuthority/Source/Library.rs",

		Command: "in-process: StateAuthority::Publish(<Root>)",

		Green: "the DerivedStateAuthority rows are published and current",

		Red: "StateAuthority derivation or publish failure",

		Dependencies: &[Stage::Derivations],

		Inputs: &[
			"Element/Maintain/StateAuthority/Source/Library.rs",
			"Element/Maintain/Configuration/Codegen/SkyBridgeAdaptersPolicy.json",
			"Element/Sky/Source/Function/Sky/Bridge/**",
			"Element/Wind/Source/IPC/SkyEvent.ts",
			"Target/Knowledge.redb",
		],

		Outputs: &["Target/Knowledge.redb"],

		Owner_Inputs: &["Element/Maintain/StateAuthority/Source/Library.rs"],
	},
	StageDescriptor {
		Stage: Stage::Provenance,

		ID: "provenance",

		Label: "Maintain Provenance",

		Owner: "Element/Maintain/Configuration/Source/Provenance/Run.rs",

		Command: "Target/debug/Maintain.exe Provenance",

		Green: "exit 0; the provenance ledger is written and Provenance --Check has no findings",

		Red: "provenance write or derivation failure",

		Dependencies: &[Stage::Derivations, Stage::StateAuthorityPublish],

		Inputs: &[
			"Element/Maintain/Configuration/Source/Provenance/**",
			"Element/Maintain/Generator/Source/Provenance/**",
			"Element/Maintain/Configuration/Source/Registry.rs",
			"Element/Maintain/Configuration/Source/Registry/**",
			"Element/Maintain/GeneratorRegistry/Source",
			"Target/Knowledge.redb",
		],

		Outputs: &["Target/Knowledge.redb"],

		Owner_Inputs: &[
			"Element/Maintain/Configuration/Source/Provenance/Run.rs",
			"Element/Maintain/Configuration/Source/Provenance/Domain.rs",
			"Element/Maintain/Configuration/Source/Provenance/Manifest.rs",
		],
	},
	StageDescriptor {
		Stage: Stage::RegistryProjectionPublish,

		ID: "registry-projection-publish",

		Label: "Maintain Registry Projection",

		Owner: "Element/Maintain/Configuration/Source/Registry/Projection.rs",

		Command: "in-process: Registry::Projection::Publish(<Root>)",

		Green: "the DerivedGenerationRegistry rows are published and current",

		Red: "Registry projection publish failure",

		Dependencies: &[Stage::Provenance],

		Inputs: &[
			"Element/Maintain/Configuration/Source/Registry.rs",
			"Element/Maintain/Configuration/Source/Registry/**",
			"Element/Maintain/GeneratorRegistry/Source",
		],

		Outputs: &["Target/Knowledge.redb"],

		Owner_Inputs: &[
			"Element/Maintain/Configuration/Source/Registry/Projection.rs",
		],
	},
	StageDescriptor {
		Stage: Stage::Integrality,

		ID: "integrality",

		Label: "Maintain Build Integrality",

		Owner: "Element/Maintain/Configuration/Source/Build/Driver/Integrality.rs",

		Command: "in-process: Build::Driver::Integrality::Fn(<Root>)",

		Green: "every registered generator, catalog domain, gate row and validator is reachable from the normal build graph",

		Red: "one or more missing reachability links, named in the refusal",

		Dependencies: &[Stage::RegistryProjectionPublish],

		Inputs: &[
			"Element/Maintain/Configuration/Source/Build/Driver/Integrality.rs",
			"Element/Maintain/Configuration/Source/Build/Pipeline.rs",
			"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
			"Element/Maintain/Configuration/Source/Validate/**",
			"Element/Maintain/ValidateModel/Source/**",
			"Element/Maintain/Configuration/Source/Registry.rs",
			"Element/Maintain/Configuration/Source/Registry/**",
			"Element/Maintain/GeneratorRegistry/Source",
		],

		Outputs: &[],

		Owner_Inputs: &[
			"Element/Maintain/Configuration/Source/Build/Driver/Integrality.rs",
		],
	},
	StageDescriptor {
		Stage: Stage::StoreCompact,

		ID: "store-compact",

		Label: "Maintain Store Compact",

		Owner: "Substrate/Store/Source/Derived/Compact.rs",

		Command: "in-process: Store::Derived::Compact::Fn(<Root>/Target/Knowledge.redb)",

		Green: "the Knowledge store is compacted (or absent: no-op) before Gate::Fn",

		Red: "compaction refusal for an existing Knowledge store",

		Dependencies: &[Stage::Provenance, Stage::RegistryProjectionPublish],

		Inputs: &["Target/Knowledge.redb"],

		Outputs: &["Target/Knowledge.redb"],

		Owner_Inputs: &["Substrate/Store/Source/Derived/Compact.rs"],
	},
	StageDescriptor {
		Stage: Stage::Gate,

		ID: "gate",

		Label: "Maintain Gate",

		Owner: "Element/Maintain/Configuration/Source/Gate.rs",

		Command: "Target/debug/Maintain.exe Gate",

		Green: "pre-Gate settle compacts Target/Knowledge.redb through Store::Derived::Compact::Fn (absent store is a no-op), then every Gate::Fn outcome has Passed=true",

		Red: "compaction refusal or any failed Gate outcome; the refusal names every failed outcome",

		Dependencies: &[
			Stage::StoreCompact,
			Stage::Integrality,
			Stage::Provenance,
		],

		Inputs: &[
			"Element/Maintain/Configuration/Source/Gate.rs",
			"Element/Maintain/Configuration/Source/Gate/**",
			"Element/Maintain/Configuration/Source/Validate/**",
			"Element/Maintain/ValidateModel/Source/**",
			"Element/Maintain/Configuration/Source/Provenance/**",
			"Element/Maintain/Configuration/Source/Registry.rs",
			"Element/Maintain/Configuration/Source/Registry/**",
			"Element/Maintain/GeneratorRegistry/Source",
			"Target/Knowledge.redb",
		],

		Outputs: &[],

		Owner_Inputs: &[
			"Element/Maintain/Configuration/Source/Gate.rs",
			"Element/Maintain/Configuration/Source/Gate",
		],
	},
	StageDescriptor {
		Stage: Stage::Implementation,

		ID: "implementation",

		Label: "Maintain Implementation",

		Owner: "Element/Maintain/Implementation/Source/Implementation/Derive/Write.rs",

		Command: "Target/debug/Maintain.exe Implementation",

		Green: "exit 0; the implementation ledger is written and Implementation --Check reports current",

		Red: "implementation derivation or write failure",

		Dependencies: &[Stage::Gate],

		Inputs: &[
			"Element/Maintain/Implementation/**",
			"Target/Knowledge.redb",
		],

		Outputs: &["Target/Knowledge.redb"],

		Owner_Inputs: &[
			"Element/Maintain/Implementation/Source/Implementation/Derive/Write.rs",
			"Element/Maintain/Implementation/Source/Implementation/Declared.rs",
		],
	},
	StageDescriptor {
		Stage: Stage::Manual,

		ID: "manual",

		Label: "Maintain Manual",

		Owner: "Element/Maintain/Manual/Source/Run.rs",

		Command: "Target/debug/Maintain.exe Manual",

		Green: "exit 0; the generated manual is written and Manual --Check reports current",

		Red: "manual render/write failure or Manual --Check difference",

		Dependencies: &[Stage::Implementation],

		Inputs: &[
			"Element/Maintain/Manual/Source/**",
			"Element/Maintain/Configuration/Source/Manual/**",
			".config/land/profiles.toml",
			".vscode/land-config.json",
		],

		Outputs: &["Documentation/Manual/**"],

		Owner_Inputs: &[
			"Element/Maintain/Manual/Source/Run.rs",
			"Element/Maintain/Manual/Source",
			"Element/Maintain/Configuration/Source/Manual/Catalog.rs",
			"Element/Maintain/Configuration/Source/Manual/Run.rs",
		],
	},
];

/// Typed Container body row for one semantic build stage descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageRow {
	/// Stable kebab semantic identifier.
	pub ID: String,

	/// Human-readable stage label.
	pub Label: String,

	/// Source owner that implements the stage.
	pub Owner: String,

	/// Exact standalone command or in-process owner call.
	pub Command: String,

	/// What a green result proves.
	pub Green: String,

	/// What a red result names.
	pub Red: String,

	/// One-based position in the semantic stage declaration order.
	pub Order: u8,

	/// Semantic stages that must run before this stage.
	pub Dependencies: Vec<String>,

	/// Declared root-relative input selectors.
	pub Inputs: Vec<String>,

	/// Declared root-relative output selectors.
	pub Outputs: Vec<String>,

	/// Source paths forming the stage owner's semantic identity.
	pub Owner_Inputs: Vec<String>,

	/// Readable semantic generator identity.
	pub Generator: String,
}

Common::Define_Notice_Kind!(BuildStageKind, "BuildStage", StageRow);

impl Stage {
	/// Every semantic stage in declaration order.
	pub const fn All() -> &'static [Stage] { All_Stages }

	/// Every semantic stage descriptor row in declaration order.
	pub const fn Descriptors() -> &'static [StageDescriptor] {
		Stage_Descriptors
	}

	/// The one descriptor row for this stage.
	pub const fn Descriptor(&self) -> &'static StageDescriptor {
		match self {
			Self::RestInspectFact => &Stage_Descriptors[0],

			Self::OrderCheck => &Stage_Descriptors[1],

			Self::Facts => &Stage_Descriptors[2],

			Self::Codegen => &Stage_Descriptors[3],

			Self::Derivations => &Stage_Descriptors[4],

			Self::StateAuthorityPublish => &Stage_Descriptors[5],

			Self::Provenance => &Stage_Descriptors[6],

			Self::RegistryProjectionPublish => &Stage_Descriptors[7],

			Self::Integrality => &Stage_Descriptors[8],

			Self::StoreCompact => &Stage_Descriptors[9],

			Self::Gate => &Stage_Descriptors[10],

			Self::Implementation => &Stage_Descriptors[11],

			Self::Manual => &Stage_Descriptors[12],
		}
	}

	/// Resolve one semantic stage id (Stage::ID()) to its DAG node.
	pub fn From_ID(ID: &str) -> Option<Self> {
		All_Stages.iter().copied().find(|Each| Each.ID() == ID)
	}

	/// Stable kebab semantic identifier, also the checkpoint slot key.
	pub fn ID(&self) -> &'static str { self.Descriptor().ID }

	/// Semantic checkpoint slot key in the shared verification ledger.
	pub fn Checkpoint_Key(&self) -> &'static str { self.ID() }

	/// The human-readable stage label.
	pub const fn Label(&self) -> &'static str { self.Descriptor().Label }

	/// The source owner that implements the stage.
	pub const fn Owner(&self) -> &'static str { self.Descriptor().Owner }

	/// The exact standalone command (or in-process owner call) for this stage.
	pub const fn Command(&self) -> &'static str { self.Descriptor().Command }

	/// What a green result proves.
	pub const fn Green(&self) -> &'static str { self.Descriptor().Green }

	/// What a red result names.
	pub const fn Red(&self) -> &'static str { self.Descriptor().Red }

	/// One-based position in the semantic stage declaration order.
	pub fn Order(&self) -> u8 {
		All_Stages
			.iter()
			.position(|Each| Each == self)
			.map(|Index| Index as u8 + 1)
			.unwrap_or(0)
	}

	/// The semantic stages that must run before this one.
	pub fn Dependencies(&self) -> &'static [Stage] {
		self.Descriptor().Dependencies
	}

	/// Declared root-relative input selectors for affected-stage selection.
	pub fn Inputs(&self) -> &'static [&'static str] { self.Descriptor().Inputs }

	/// Declared root-relative output selectors for affected-stage selection.
	pub fn Outputs(&self) -> &'static [&'static str] {
		self.Descriptor().Outputs
	}

	/// Source paths whose content forms the stage owner's semantic identity.
	pub fn Owner_Inputs(&self) -> &'static [&'static str] {
		self.Descriptor().Owner_Inputs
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

	/// Canonical Container row projection of this stage descriptor
	/// (Container<BuildStageKind>): the typed, procedurally feedable form of
	/// the descriptor for generators, gates and projections.
	pub fn Container(&self) -> Common::Notice::Container<BuildStageKind> {
		let Descriptor = self.Descriptor();

		let Row = StageRow {
			ID: Descriptor.ID.to_string(),

			Label: Descriptor.Label.to_string(),

			Owner: Descriptor.Owner.to_string(),

			Command: Descriptor.Command.to_string(),

			Green: Descriptor.Green.to_string(),

			Red: Descriptor.Red.to_string(),

			Order: self.Order(),

			Dependencies: Descriptor
				.Dependencies
				.iter()
				.map(|Each| Each.ID().to_string())
				.collect(),

			Inputs: Descriptor
				.Inputs
				.iter()
				.map(|Each| Each.to_string())
				.collect(),

			Outputs: Descriptor
				.Outputs
				.iter()
				.map(|Each| Each.to_string())
				.collect(),

			Owner_Inputs: Descriptor
				.Owner_Inputs
				.iter()
				.map(|Each| Each.to_string())
				.collect(),

			Generator: self.Generator(),
		};

		Common::Notice::Container::<BuildStageKind>::From_Body(
			format!("build.stage.{}", Descriptor.ID),
			Row,
		)
	}

	/// Every semantic stage as a canonical Container row in declaration order.
	pub fn Containers() -> Vec<Common::Notice::Container<BuildStageKind>> {
		All_Stages.iter().map(|Each| Each.Container()).collect()
	}
}

/// Validates the semantic stage descriptor table: one row per Stage in
/// declaration order, unique non-empty ID/Label/Owner/Command/Green/Red, unique
/// non-empty Inputs/Outputs/Owner_Inputs selectors, every Dependency a declared
/// stage with no self-dependency and no cycle, and every Container projection
/// valid through the Kind validation hook.
///
/// # Errors
///
/// Returns the first violated descriptor invariant.
pub fn Validate_Descriptors() -> Result<(), String> {
	let Descriptors = Stage_Descriptors;

	if Descriptors.len() != All_Stages.len() {
		return Err(format!(
			"stage descriptors: {} rows for {} stages",
			Descriptors.len(),
			All_Stages.len()
		));
	}

	for (Index, Descriptor) in Descriptors.iter().enumerate() {
		if Descriptor.Stage != All_Stages[Index] {
			return Err(format!(
				"stage descriptors: row {Index} is {} but stage order is {}",
				Descriptor.Stage.ID(),
				All_Stages[Index].ID()
			));
		}

		if Descriptor.ID.is_empty()
			|| Descriptor.Label.is_empty()
			|| Descriptor.Owner.is_empty()
			|| Descriptor.Command.is_empty()
			|| Descriptor.Green.is_empty()
			|| Descriptor.Red.is_empty()
		{
			return Err(format!(
				"stage descriptors: {} has an empty field",
				Descriptor.ID
			));
		}

		if Descriptor.ID != Descriptor.Stage.ID() {
			return Err(format!(
				"stage descriptors: {} row id differs from its stage id {}",
				Descriptor.ID,
				Descriptor.Stage.ID()
			));
		}

		for (Field, Value) in [
			("ID", Descriptor.ID),
			("Label", Descriptor.Label),
			("Owner", Descriptor.Owner),
		] {
			if Descriptors.iter().skip(Index + 1).any(|Each| {
				match Field {
					"ID" => Each.ID == Value,
					"Label" => Each.Label == Value,
					_ => Each.Owner == Value,
				}
			}) {
				return Err(format!(
					"stage descriptors: duplicate {Field} {Value}"
				));
			}
		}

		for (Label, List) in [
			("Inputs", Descriptor.Inputs),
			("Outputs", Descriptor.Outputs),
			("Owner_Inputs", Descriptor.Owner_Inputs),
		] {
			for (At, Selector) in List.iter().enumerate() {
				if Selector.is_empty() {
					return Err(format!(
						"stage descriptors: {} {Label} selector {At} is empty",
						Descriptor.ID
					));
				}

				if List.iter().skip(At + 1).any(|Each| Each == Selector) {
					return Err(format!(
						"stage descriptors: {} repeats {Label} selector {Selector}",
						Descriptor.ID
					));
				}
			}
		}

		for Dependency in Descriptor.Dependencies {
			if !All_Stages.contains(Dependency) {
				return Err(format!(
					"stage descriptors: {} depends on undeclared stage {}",
					Descriptor.ID,
					Dependency.ID()
				));
			}

			if Dependency == &Descriptor.Stage {
				return Err(format!(
					"stage descriptors: {} depends on itself",
					Descriptor.ID
				));
			}
		}
	}

	let mut Done: Vec<Stage> = Vec::new();

	for Stage in All_Stages {
		let mut Visiting: Vec<Stage> = Vec::new();

		Visit_Stage(*Stage, &mut Visiting, &mut Done)?;
	}

	for Container in Stage::Containers() {
		Container.Validate().map_err(|Cause| {
			format!("stage container {}: {Cause}", Container.Id())
		})?;
	}

	Ok(())
}

/// Depth-first dependency cycle check over the semantic stage table.
fn Visit_Stage(
	Stage: Stage,

	Visiting: &mut Vec<Stage>,

	Done: &mut Vec<Stage>,
) -> Result<(), String> {
	if Done.contains(&Stage) {
		return Ok(());
	}

	if Visiting.contains(&Stage) {
		return Err(format!(
			"stage descriptors: dependency cycle at {}",
			Stage.ID()
		));
	}

	Visiting.push(Stage);

	for Dependency in Stage.Dependencies() {
		Visit_Stage(*Dependency, Visiting, Done)?;
	}

	Visiting.pop();

	Done.push(Stage);

	Ok(())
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
	pub Changed: bool,

	/// Human-readable detail for the shared outcome report.
	pub Detail: String,
}

impl Stage_Result {
	/// One successful stage result.
	pub fn New(Changed: bool, Detail: impl Into<String>) -> Self {
		Stage_Result { Changed, Detail: Detail.into() }
	}
}

/// Shared outcome of one DAG stage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stage_Outcome {
	/// Semantic stage.
	pub Stage: Stage,

	/// Stable stage id (`Stage::ID()`).
	pub ID: String,

	/// Ran, resumed or failed.
	pub Status: Status,

	/// Checkpoint cache decision when the stage was probed.
	pub Cache: Option<Hosted::Stage::Cache_Status>,

	/// Checkpoint rebuild reason when the stage was probed.
	pub Why: Option<Hosted::Stage::Why_Rebuilt>,

	/// Whether the stage body changed anything.
	pub Changed: bool,

	/// Stage detail or checkpoint note.
	pub Detail: String,
}

/// Shared outcome report for one pipeline run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
	/// The selection that ran, when the run came from a named surface.
	pub Selection: Option<Selection>,

	/// One outcome per selected stage in execution order.
	pub Stages: Vec<Stage_Outcome>,

	/// Whether every selected stage passed.
	pub Passed: bool,

	/// Whether this run bypassed every checkpoint probe/record and nested
	/// verification cache (the `Run_Full` / `Run_Stages_Full` path used by
	/// `--Full` / `--Release` adapters); forced runs never resume a checkpoint
	/// and mark every ran stage `cache=uncached` / `why=cache-disabled`.
	pub Bypass: bool,

	/// Verification-ledger prune summary from this run's maintenance pass,
	/// when maintenance ran (`Run`/`Run_Stages` with `Force=false`);
	/// full/release bypass runs and deferred-maintenance callers
	/// (`Run_Stages_Deferred`) leave this `None` because they prune nothing
	/// here.
	pub Verification_Prune: Option<crate::Validate::Incremental::Prune_Report>,

	/// Impact closure context for this run, when known: named `Selection` runs
	/// carry the full closure from the one `Validate::Impact` owner;
	/// affected-subset runs (`Run_Stages`) leave this `None` unless the caller
	/// attaches its closure with `With_Impact`.
	pub Impact: Option<crate::Validate::Impact::Closure>,

	/// Additive `shard_provenance` report projection
	/// (`Provenance::Shard::Report_JSON`) snapshotted at the run root, when
	/// known; `None` projects as JSON null (unavailable telemetry).
	pub Shard_Provenance: Option<serde_json::Value>,

	/// Additive `certificate_outcomes` report projection
	/// (`Validate::Certificate::Outcomes_JSON`) snapshotted at the run root,
	/// when known; `None` projects as JSON null.
	pub Certificate_Outcomes: Option<serde_json::Value>,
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
	pub fn Outcome(&self, Node: Stage) -> Option<&Stage_Outcome> {
		self.Stages.iter().find(|Each| Each.Stage == Node)
	}

	/// Attach the Impact closure context supplied by the caller that selected
	/// this run; returns the updated report for chaining.
	pub fn With_Impact(
		mut self,

		Impact: crate::Validate::Impact::Closure,
	) -> Self {
		self.Impact = Some(Impact);

		self
	}

	/// Attach a verification prune summary supplied by maintenance; returns the
	/// updated report for chaining.
	pub fn With_Verification_Prune(
		mut self,

		Prune: crate::Validate::Incremental::Prune_Report,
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
	/// `Performance::Metrics::Stage::Outcome_Savings::Fn` aggregation.
	pub fn Cache_Savings(&self) -> serde_json::Value {
		let Rows: Vec<crate::Performance::Metrics::Stage::Outcome_Row::Struct> =
			self.Stages
				.iter()
				.map(|Each| {
					crate::Performance::Metrics::Stage::Outcome_Row::Struct {
						Cache: Each.Cache,

						Ran: Each.Status == Status::Ran,

						Resumed: Each.Status == Status::Resumed,

						Failed: Each.Status == Status::Failed,
					}
				})
				.collect();

		crate::Performance::Metrics::Stage::Outcome_Savings::Fn(&Rows)
	}

	/// Machine-readable projection of this report owner (`Build::Pipeline`
	/// stages, status, cache decision, rebuild reason and savings, plus
	/// additive `impact`/`verification_prune`/`shard_provenance`/
	/// `certificate_outcomes` context when present).
	pub fn To_JSON(&self) -> serde_json::Value {
		let Stages: Vec<serde_json::Value> = self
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
				crate::Performance::Metrics::Render::Line::Fn("stage", Value)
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
			crate::Performance::Metrics::Render::Line::Fn("savings", Savings)
		{
			Out.push_str(&Line);

			Out.push('\n');
		}

		if let Some(Shard) = &self.Shard_Provenance {
			if let Some(Line) = crate::Performance::Metrics::Render::Line::Fn(
				"shard-provenance",
				serde_json::json!({ "shard_provenance": Shard }),
			) {
				Out.push_str(&Line);

				Out.push('\n');
			}
		}

		if let Some(Certificate) = &self.Certificate_Outcomes {
			if let Some(Line) = crate::Performance::Metrics::Render::Line::Fn(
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
pub fn Order_Stages(Selected: &[Stage]) -> Result<Vec<Stage>, String> {
	let mut Set: Vec<Stage> = Vec::new();

	for Node in Selected {
		if !Set.contains(Node) {
			Set.push(*Node);
		}
	}

	let Position = |Node: Stage| -> usize {
		All_Stages.iter().position(|Each| *Each == Node).unwrap_or(usize::MAX)
	};

	let Priority: Vec<usize> = Set.iter().map(|Each| Position(*Each)).collect();

	let Predecessors: Vec<Vec<usize>> = (0..Set.len())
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
		let Cyclic: Vec<String> = Cyclic_Indices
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
	_Root: &Path,

	Selection_Kind: Selection,
) -> Result<Vec<Stage>, String> {
	Order_Stages(Selection_Kind.Stages())
}

/// Stages affected by the changed root-relative paths: changed producers plus
/// transitive dependents, in DAG order.
pub fn Affected(
	_Root: &Path,

	Changed: &[String],
) -> Result<Vec<Stage>, String> {
	let mut Hit: Vec<Stage> = Vec::new();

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
pub fn Retired_Checkpoint_Row(Entry: &Hosted::Cache::Entry::Entry) -> bool {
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
pub fn Prune_Verification(
	Root: &Path,
) -> crate::Validate::Incremental::Prune_Report {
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
pub fn Invalidate_Verification(Root: &Path, Changed: &[String]) -> usize {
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
	Root: &Path,

	Force: bool,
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
fn Selection_Impact(Root: &Path) -> Option<crate::Validate::Impact::Closure> {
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
	Root: &Path,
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
pub fn Run(Root: &Path, Selection_Kind: Selection) -> Result<Report, String> {
	Run_Mode(Root, Selection_Kind, false)
}

/// Run one CLI surface with every checkpoint cache bypassed (neither probed
/// nor recorded); the full stage set always runs and never narrows.
pub fn Run_Full(
	Root: &Path,

	Selection_Kind: Selection,
) -> Result<Report, String> {
	Run_Mode(Root, Selection_Kind, true)
}

fn Run_Mode(
	Root: &Path,

	Selection_Kind: Selection,

	Force: bool,
) -> Result<Report, String> {
	let Bypass = match Force {
		true => Some(crate::Validate::Incremental::Bypass_Scope::Enter()),

		false => None,
	};

	let Ordered = Plan(Root, Selection_Kind)?;

	let mut Outcomes: Vec<Stage_Outcome> = Vec::new();

	let mut Last_Group: Option<crate::Regenerate::Stage::RegenerateStageEnum> =
		None;

	for Node in Ordered {
		if Selection_Kind == Selection::Regenerate {
			if let Some(Group) =
				crate::Regenerate::Stage::RegenerateStageEnum::For_Pipeline_Stage(Node)

			{
				if Last_Group != Some(Group) {
					println!(
						"regenerate: [{}/{}] {}",

						Group.Order(),

						crate::Regenerate::Stage::RegenerateStageEnum::All().len(),

						Group.Label()
					);

					Last_Group = Some(Group);
				}
			}
		}

		let Outcome = Run_One(
			Root,
			Node,
			&Stage_Digests,
			&mut |Node, Root| Execute_Stage(Node, Root, Selection_Kind.Label()),
			Force,
		)?;

		Outcomes.push(Outcome);
	}

	if Selection_Kind == Selection::Regenerate {
		println!(
			"regenerate: all {} stages passed",
			crate::Regenerate::Stage::RegenerateStageEnum::All().len()
		);
	}

	drop(Bypass);

	let Verification_Prune = Maintain_Verification(Root, Force);

	let (Shard_Provenance, Certificate_Outcomes) = Report_Observability(Root);

	let Report = Report {
		Selection: Some(Selection_Kind),

		Stages: Outcomes,

		Passed: true,

		Bypass: Force,

		Verification_Prune,

		Impact: Selection_Impact(Root),

		Shard_Provenance,

		Certificate_Outcomes,
	};

	let _ = crate::Performance::Metrics::Emit::Pipeline::Fn(Root, &Report);

	let _ = Hosted::Scan::Cache::Collect_After_Write(Root);

	Ok(Report)
}

/// Run an arbitrary affected-stage subset in DAG order with checkpoint/resume.
pub fn Run_Stages(Root: &Path, Stages: &[Stage]) -> Result<Report, String> {
	Run_Stages_Mode(Root, Stages, false, true)
}

/// Run an arbitrary stage subset with every checkpoint cache bypassed.
pub fn Run_Stages_Full(
	Root: &Path,

	Stages: &[Stage],
) -> Result<Report, String> {
	Run_Stages_Mode(Root, Stages, true, true)
}

/// Run an arbitrary stage subset with checkpoint/resume and verification cache
/// maintenance deferred to the caller (Watch performs one combined
/// invalidation/prune pass after its scenario and test phases).
pub fn Run_Stages_Deferred(
	Root: &Path,

	Stages: &[Stage],
) -> Result<Report, String> {
	Run_Stages_Mode(Root, Stages, false, false)
}

/// `Run_Stages_Full` with verification cache maintenance deferred to the
/// caller so a Watch cycle never prunes twice.
pub fn Run_Stages_Full_Deferred(
	Root: &Path,

	Stages: &[Stage],
) -> Result<Report, String> {
	Run_Stages_Mode(Root, Stages, true, false)
}

fn Run_Stages_Mode(
	Root: &Path,

	Stages: &[Stage],

	Force: bool,

	Maintain: bool,
) -> Result<Report, String> {
	let Bypass = match Force {
		true => Some(crate::Validate::Incremental::Bypass_Scope::Enter()),

		false => None,
	};

	let Ordered = Order_Stages(Stages)?;

	let mut Outcomes: Vec<Stage_Outcome> = Vec::new();

	for Node in Ordered {
		let Outcome = Run_One(
			Root,
			Node,
			&Stage_Digests,
			&mut |Node, Root| Execute_Stage(Node, Root, "pipeline"),
			Force,
		)?;

		Outcomes.push(Outcome);
	}

	drop(Bypass);

	let Verification_Prune = match Maintain {
		true => Maintain_Verification(Root, Force),

		false => None,
	};

	let (Shard_Provenance, Certificate_Outcomes) = Report_Observability(Root);

	let Report = Report {
		Selection: None,

		Stages: Outcomes,

		Passed: true,

		Bypass: Force,

		Verification_Prune,

		Impact: None,

		Shard_Provenance,

		Certificate_Outcomes,
	};

	let _ = crate::Performance::Metrics::Emit::Pipeline::Fn(Root, &Report);

	let _ = Hosted::Scan::Cache::Collect_After_Write(Root);

	Ok(Report)
}

/// Execute one selection with an explicit digest function and stage-body seam.
pub fn Run_With<D, F>(
	Root: &Path,

	Selection_Kind: Selection,

	Digests: D,

	Execute: F,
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
	Root: &Path,

	Selection_Kind: Selection,

	Digests: D,

	Execute: F,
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
	Root: &Path,

	Stages: &[Stage],

	Digests: D,

	Execute: F,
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
	Root: &Path,

	Stages: &[Stage],

	Digests: D,

	Execute: F,
) -> Result<Report, String>
where
	D: Fn(&Path, Stage) -> Option<crate::Regenerate::Checkpoint::Digests>,
	F: FnMut(Stage, &Path) -> Result<Stage_Result, String>, {
	let Ordered = Order_Stages(Stages)?;

	Run_Plan(Root, Ordered, None, Digests, Execute, true)
}

fn Run_Plan<D, F>(
	Root: &Path,

	Ordered: Vec<Stage>,

	Selection_Kind: Option<Selection>,

	Digests: D,

	mut Execute: F,

	Force: bool,
) -> Result<Report, String>
where
	D: Fn(&Path, Stage) -> Option<crate::Regenerate::Checkpoint::Digests>,
	F: FnMut(Stage, &Path) -> Result<Stage_Result, String>, {
	let _Bypass = match Force {
		true => Some(crate::Validate::Incremental::Bypass_Scope::Enter()),

		false => None,
	};

	let mut Outcomes: Vec<Stage_Outcome> = Vec::new();

	for Node in Ordered {
		let Outcome = Run_One(Root, Node, &Digests, &mut Execute, Force)?;

		Outcomes.push(Outcome);
	}

	let (Shard_Provenance, Certificate_Outcomes) = Report_Observability(Root);

	Ok(Report {
		Selection: Selection_Kind,

		Stages: Outcomes,

		Passed: true,

		Bypass: Force,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance,

		Certificate_Outcomes,
	})
}

fn Run_One<D, F>(
	Root: &Path,

	Node: Stage,

	Digests: &D,

	Execute: &mut F,

	Force: bool,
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
					Stage: Node,
					ID: Node.ID().to_string(),
					Status: Status::Resumed,
					Cache: Some(Probe.Cache()),
					Why: Some(Probe.Why()),
					Changed: false,
					Detail: String::from("checkpoint current"),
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
				Stage: Node,
				ID: Node.ID().to_string(),
				Status: Status::Ran,
				Cache: match Force {
					true => Some(Hosted::Stage::Cache_Status::Uncached),

					false => None,
				},
				Why: match Force {
					true => Some(Hosted::Stage::Why_Rebuilt::Cache_Disabled),

					false => None,
				},
				Changed: Result.Changed,
				Detail: Result.Detail,
			})
		},

		Err(Why) => Err(Why),
	}
}

fn Reason(Why: Generator::Runtime::Error::RuntimeErrorEnum) -> String {
	match Why {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(Text) => Text,

		Other => Other.to_string(),
	}
}

fn Normalize_Path(Raw: &str) -> String {
	let mut Text = Hosted::Path::Slash::Fn(Raw.trim());

	while let Some(Rest) = Text.strip_prefix("./") {
		Text = Rest.to_string();
	}

	Text.trim_start_matches('/').trim_end_matches('/').to_string()
}

fn Selector_Matches(Selector: &str, Path: &str) -> bool {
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

fn Derivation_Selected(Entry: &crate::Derivation::Catalog::Entry) -> bool {
	Entry.ID != "Maintain.Provenance"
		&& (Entry.Ledger.Policy != "BuildOnly"
			|| Entry
				.Ledger
				.Outputs
				.iter()
				.any(|Output| Output.starts_with("Target/Knowledge.redb#")))
}

fn Gate_Row_Inputs_Digest(
	Root: &Path,

	Name: &str,

	Fallback: &[&str],
) -> String {
	if let Some(Row) = crate::Registry::Derivation::Gates::Fn()
		.iter()
		.find(|Each| Each.Name == Name)
	{
		let Declared: Vec<&str> =
			Row.Inputs.iter().map(|Each| Each.Value).collect();

		if !Declared.is_empty() {
			return ::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(
				Root, &Declared,
			);
		}
	}

	::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(Root, Fallback)
}

fn Ledger_Inputs_Digest(Root: &Path, ID: &str, Fallback: &[&str]) -> String {
	for Row in ::GeneratorRegistry::Derivation::Derivations::Fn() {
		if Row.Ledger.ID == ID {
			return ::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(
				Root,
				Row.Ledger.Inputs,
			);
		}
	}

	for Row in ::GeneratorRegistry::Generator::Generators::Fn() {
		if Row.ID == ID {
			return ::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(
				Root, Row.Inputs,
			);
		}
	}

	for Row in ::GeneratorRegistry::Artifact::Other_Artifacts::Fn() {
		if Row.Ledger.ID == ID {
			return ::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(
				Root,
				Row.Ledger.Inputs,
			);
		}
	}

	::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(Root, Fallback)
}

fn Declared_Output_State(Root: &Path, Outputs: &[&str]) -> String {
	let Rows = ::Generator::Provenance::Digest::Declared::Outputs::Fn(Root, Outputs);

	Hosted::Stage::Cache::Digest_Outputs(&Rows)
}

fn Ledger_Outputs_Digest(Root: &Path, ID: &str, Fallback: &[&str]) -> String {
	for Row in ::GeneratorRegistry::Derivation::Derivations::Fn() {
		if Row.Ledger.ID == ID {
			return Declared_Output_State(Root, Row.Ledger.Outputs);
		}
	}

	for Row in ::GeneratorRegistry::Generator::Generators::Fn() {
		if Row.ID == ID {
			return Declared_Output_State(Root, Row.Outputs);
		}
	}

	for Row in ::GeneratorRegistry::Artifact::Other_Artifacts::Fn() {
		if Row.Ledger.ID == ID {
			return Declared_Output_State(Root, Row.Ledger.Outputs);
		}
	}

	Declared_Output_State(Root, Fallback)
}

fn Combine(Parts: &[&str]) -> String { Hosted::Stage::Digest_Parts(Parts) }

fn Codegen_Inputs_Digest(Root: &Path) -> String {
	let mut Parts: Vec<String> =
		vec![String::from("land.build-pipeline-codegen/1")];

	for (Name, Operation) in
		crate::Codegen::Engine::All::Operations::Const.iter()
	{
		let mut Digest = String::from("unregistered");

		if let Some(Row) = crate::Registry::Codegen::Find::Fn(*Operation) {
			if let Some(Generator) =
				::GeneratorRegistry::Generator::Generators::Fn().iter().find(|Each| {
					Each.ID == crate::Registry::Codegen::Ledger_ID::Fn(Row)
				}) {
				let Input =
					::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(
						Root,
						Generator.Inputs,
					);

				let Outputs = ::Generator::Provenance::Digest::Declared::Outputs::Fn(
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

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

fn Derivations_Inputs_Digest(Root: &Path) -> String {
	let mut Parts: Vec<String> =
		vec![String::from("land.build-pipeline-derivations/1")];

	for Entry in crate::Derivation::Catalog::All() {
		if !Derivation_Selected(&Entry) {
			continue;
		}

		let Input = ::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(
			Root,
			Entry.Ledger.Inputs,
		);

		Parts.push(format!("{}@{}\t{}", Entry.ID, Entry.Version, Input));
	}

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

fn StateAuthority_Inputs_Digest(Root: &Path) -> Option<String> {
	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<::StateAuthority::Domain::Struct::Struct>(&::StateAuthority::Model::Input::Struct::Struct::New(Root))
		.ok()?;

	let Output = Ledger_Outputs_Digest(
		Root,
		"Maintain.StateAuthority",
		&[
			"Target/Knowledge.redb#DerivedStateAuthority",
			::StateAuthority::Constant::Identity::TS_Artifact::Const,
		],
	);

	Some(Combine(&[&Key.0, &Output]))
}

fn Provenance_Inputs_Digest(Root: &Path) -> Option<String> {
	let Input = crate::Provenance::Domain::Input { Root: Root.to_path_buf() };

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

fn Manual_Inputs_Digest(Root: &Path) -> Option<String> {
	let Catalog = crate::Manual::Catalog::Fn(Root).ok()?;

	let Catalog_JSON = ::Manual::JSON::Fn(&Catalog).ok()?;

	let Input = ::Manual::Pages::Input_Digest(&Catalog, &Catalog_JSON).ok()?;

	let Output = Declared_Output_State(Root, &[::Manual::Paths::Root]);

	Some(Combine(&[&Input, &Output]))
}

fn Owner_Digest(Root: &Path, Node: Stage) -> String {
	let mut Declared: Vec<&str> =
		vec!["Element/Maintain/Configuration/Source/Build/Pipeline.rs"];

	Declared.extend_from_slice(Node.Owner_Inputs());

	::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(Root, &Declared)
}

fn Stage_Digests(
	Root: &Path,

	Node: Stage,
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
					"Element/Maintain/Configuration/Source/Registry/**",
					"Element/Maintain/GeneratorRegistry/Source",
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
					"Element/Maintain/GeneratorRegistry/Source",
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
					"Element/Maintain/Configuration/Source/Registry/**",
					"Element/Maintain/GeneratorRegistry/Source",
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
	Node: Stage,

	Root: &Path,

	Mode: &str,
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

			let Entries: Vec<crate::Derivation::Catalog::Entry> =
				crate::Derivation::Catalog::All()
					.into_iter()
					.filter(Derivation_Selected)
					.collect();

			let Preferred: Vec<String> =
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
			let Changed = ::StateAuthority::Derived::Publish::Fn(Root)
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
			let mut Failed: Vec<String> = Vec::new();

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
