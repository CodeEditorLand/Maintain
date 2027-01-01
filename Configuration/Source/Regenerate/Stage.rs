//! # Regenerate::Stage: the seven-stage CLI view over the shared stage DAG
//!
//! ## Contract
//!
//! - `RegenerateStageEnum`: the seven Regenerate CLI stages in execution order. `All()`
//!   returns that order once; no second list exists. Each variant projects the
//!   semantic metadata (`Label`, `Owner`, `Command`, `Green`, `Red`) and stage
//!   grouping from the single DAG owner `Build::Pipeline::Stage`; this module
//!   owns no parallel metadata table.
//! - `Stages(&self)` returns the fine `Build::Pipeline::Stage` nodes grouped by
//!   one CLI stage; `For_Pipeline_Stage(Node)` maps a DAG node back to its CLI
//!   stage (or `None` for Build-only stages).
//! - `Label`, `Owner`, `Command`, `Green`, `Red`: the exact command and
//!   expected green/red states for one stage, used by `Regenerate --DryRun` and
//!   the task report.
//! - `MUST` keep `Rest Inspect Fact` as the historical label of the owner
//!   `Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact.rs`; its exact CLI
//!   spelling is `Rest.exe Fact` with working directory `Element/Rest`.
//! - `MUST` keep `Maintain Codegen` as the All pass over
//!   `Codegen::Engine::All::Operations::Const`; there is no `Codegen All` clap
//!   spelling.
//! - The seven-stage list stays closed: the pre-Gate Knowledge store compaction
//!   is part of the `MaintainGate` settle before `Gate::Fn` (the `StoreCompact`
//!   node grouped under `MaintainGate`), not an eighth stage.

/// One stage in the ordered post-hold regeneration CLI view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegenerateStageEnum {

	/// Run `Rest Fact` and publish the typed fact rows.
	RestInspectFact,

	/// Run ordering, facts ensure and every code generator in order.
	MaintainCodegen,

	/// Emit every selected catalog derivation in producer order and publish
	/// StateAuthority rows.
	MaintainDerivations,

	/// Write and publish the generated-artifact provenance ledger.
	MaintainProvenance,

	/// Compact the Knowledge store, then run the shared-model, generation and
	/// derivation gate harness.
	MaintainGate,

	/// Refresh the implementation-state ledger.
	MaintainImplementation,

	/// Refresh the generated build manual.
	MaintainManual,
}

impl RegenerateStageEnum {

	/// Every stage in the one post-hold order.
	pub const fn All() -> [Self; 7] {
		[
			Self::RestInspectFact,

			Self::MaintainCodegen,

			Self::MaintainDerivations,

			Self::MaintainProvenance,

			Self::MaintainGate,

			Self::MaintainImplementation,

			Self::MaintainManual,
		]
	}

	/// The representative semantic DAG stage whose metadata this CLI stage
	/// projects.
	pub const fn Pipeline_Stage(&self) -> crate::Build::Pipeline::Stage {
		match self {
			Self::RestInspectFact => {
				crate::Build::Pipeline::Stage::RestInspectFact
			},

			Self::MaintainCodegen => crate::Build::Pipeline::Stage::Codegen,

			Self::MaintainDerivations => {
				crate::Build::Pipeline::Stage::Derivations
			},

			Self::MaintainProvenance => {
				crate::Build::Pipeline::Stage::Provenance
			},

			Self::MaintainGate => crate::Build::Pipeline::Stage::Gate,

			Self::MaintainImplementation => {
				crate::Build::Pipeline::Stage::Implementation
			},

			Self::MaintainManual => crate::Build::Pipeline::Stage::Manual,
		}
	}

	/// The fine DAG stages grouped by this CLI stage, in execution order.
	pub const fn Stages(&self) -> &'static [crate::Build::Pipeline::Stage] {
		match self {
			Self::RestInspectFact => {
				&[crate::Build::Pipeline::Stage::RestInspectFact]
			},

			Self::MaintainCodegen => {
				&[
					crate::Build::Pipeline::Stage::OrderCheck,

					crate::Build::Pipeline::Stage::Facts,

					crate::Build::Pipeline::Stage::Codegen,
				]
			},

			Self::MaintainDerivations => {
				&[
					crate::Build::Pipeline::Stage::Derivations,

					crate::Build::Pipeline::Stage::StateAuthorityPublish,
				]
			},

			Self::MaintainProvenance => {
				&[crate::Build::Pipeline::Stage::Provenance]
			},

			Self::MaintainGate => {
				&[
					crate::Build::Pipeline::Stage::StoreCompact,

					crate::Build::Pipeline::Stage::Gate,
				]
			},

			Self::MaintainImplementation => {
				&[crate::Build::Pipeline::Stage::Implementation]
			},

			Self::MaintainManual => &[crate::Build::Pipeline::Stage::Manual],
		}
	}

	/// The CLI stage that groups a semantic DAG stage, when one does.
	pub const fn For_Pipeline_Stage(
		Node:crate::Build::Pipeline::Stage,
	) -> Option<Self> {
		match Node {
			crate::Build::Pipeline::Stage::RestInspectFact => {
				Some(Self::RestInspectFact)
			},

			crate::Build::Pipeline::Stage::OrderCheck
			| crate::Build::Pipeline::Stage::Facts
			| crate::Build::Pipeline::Stage::Codegen => Some(Self::MaintainCodegen),

			crate::Build::Pipeline::Stage::Derivations
			| crate::Build::Pipeline::Stage::StateAuthorityPublish => {
				Some(Self::MaintainDerivations)
			},

			crate::Build::Pipeline::Stage::Provenance => {
				Some(Self::MaintainProvenance)
			},

			crate::Build::Pipeline::Stage::StoreCompact
			| crate::Build::Pipeline::Stage::Gate => Some(Self::MaintainGate),

			crate::Build::Pipeline::Stage::Implementation => {
				Some(Self::MaintainImplementation)
			},

			crate::Build::Pipeline::Stage::Manual => Some(Self::MaintainManual),

			crate::Build::Pipeline::Stage::RegistryProjectionPublish
			| crate::Build::Pipeline::Stage::Integrality => None,
		}
	}

	/// One-based position in the pipeline.
	pub const fn Order(&self) -> u8 {
		match self {
			Self::RestInspectFact => 1,

			Self::MaintainCodegen => 2,

			Self::MaintainDerivations => 3,

			Self::MaintainProvenance => 4,

			Self::MaintainGate => 5,

			Self::MaintainImplementation => 6,

			Self::MaintainManual => 7,
		}
	}

	/// The human-readable stage label.
	pub const fn Label(&self) -> &'static str { self.Pipeline_Stage().Label() }

	/// The source owner that implements the stage.
	pub const fn Owner(&self) -> &'static str { self.Pipeline_Stage().Owner() }

	/// The exact standalone command for this stage.
	pub const fn Command(&self) -> &'static str {
		self.Pipeline_Stage().Command()
	}

	/// What a green result proves.
	pub const fn Green(&self) -> &'static str { self.Pipeline_Stage().Green() }

	/// What a red result names.
	pub const fn Red(&self) -> &'static str { self.Pipeline_Stage().Red() }
}
