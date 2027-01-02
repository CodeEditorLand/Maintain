//! # Regenerate::Stage: the six-stage CLI view over the shared stage DAG
//!
//! ## Contract
//!
//! - `RegenerateStageEnum`: the six Regenerate CLI stages in execution order,
//!   declared once through `Define_Regenerate_Stages!` (one row per CLI stage:
//!   its representative DAG stage and its grouped DAG nodes). `All`, `Order`,
//!   `Pipeline_Stage`, `Stages` and `For_Pipeline_Stage` are generated from
//!   that one declaration; semantic metadata (`Label`, `Owner`, `Command`,
//!   `Green`, `Red`) still projects from the single DAG owner
//!   `Build::Pipeline::Stage`; this module owns no parallel metadata table.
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
//! - The six-stage list stays closed: the pre-Gate Knowledge store compaction
//!   is part of the `MaintainGate` settle before `Gate::Fn` (the `StoreCompact`
//!   node grouped under `MaintainGate`), not a seventh stage.

/// Declares the one Regenerate CLI stage table: enum variants in execution
/// order plus, per stage, its representative DAG stage and grouped DAG nodes.
/// `ALL`, `All`, `Pipeline_Stage`, `Stages`, `For_Pipeline_Stage` and `Order`
/// are generated from the same rows.
macro_rules! Define_Regenerate_Stages {
	($(
		$(#[$Meta:meta])*
		$Variant:ident => {
			Pipeline: $Pipeline:ident,
			Stages: [$($Node:ident),+ $(,)?],
		}
	),+ $(,)?
) => {
		/// One stage in the ordered post-hold regeneration CLI view.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub enum RegenerateStageEnum {
			$(
				$(#[$Meta])*
				$Variant
			),+
		}

		impl RegenerateStageEnum {
			/// Every stage in the one post-hold order.
			pub const ALL: &'static [Self] = &[$(Self::$Variant),+];

			/// Every stage in the one post-hold order.
			pub const fn All() -> &'static [Self] { Self::ALL }

			/// The representative semantic DAG stage whose metadata this CLI
			/// stage projects.
			pub const fn Pipeline_Stage(&self) -> crate::Build::Pipeline::Stage {
				match self {
					$(
						Self::$Variant => crate::Build::Pipeline::Stage::$Pipeline
					),+
				}
			}

			/// The fine DAG stages grouped by this CLI stage, in execution
			/// order.
			pub const fn Stages(
				&self,
			) -> &'static [crate::Build::Pipeline::Stage] {
				match self {
					$(
						Self::$Variant => &[
						$(crate::Build::Pipeline::Stage::$Node),+
					]
					),+
				}
			}

			/// The CLI stage that groups a semantic DAG stage, when one does.
			pub const fn For_Pipeline_Stage(
				Node: crate::Build::Pipeline::Stage,
			) -> Option<Self> {
				match Node {
					$(
						$(
							crate::Build::Pipeline::Stage::$Node => Some(Self::$Variant),
						)+
					)+
					_ => None,
				}
			}

			/// One-based position in the pipeline.
			pub const fn Order(&self) -> u8 { *self as u8 + 1 }
		}
	};
}

Define_Regenerate_Stages!(
	/// Run `Rest Fact` and publish the typed fact rows.
	RestInspectFact => {
		Pipeline: RestInspectFact,
		Stages: [RestInspectFact],
	},
	/// Run ordering, facts ensure and every code generator in order.
	MaintainCodegen => {
		Pipeline: Codegen,
		Stages: [
			OrderCheck,
			Facts,
			Codegen,
		],
	},
	/// Emit every selected catalog derivation in producer order and publish
	/// StateAuthority rows.
	MaintainDerivations => {
		Pipeline: Derivations,
		Stages: [
			Derivations,
			StateAuthorityPublish,
		],
	},
	/// Write and publish the generated-artifact provenance ledger.
	MaintainProvenance => {
		Pipeline: Provenance,
		Stages: [Provenance],
	},
	/// Compact the Knowledge store, then run the shared-model, generation and
	/// derivation gate harness.
	MaintainGate => {
		Pipeline: Gate,
		Stages: [
			StoreCompact,
			Gate,
		],
	},
	/// Refresh the generated build manual.
	MaintainManual => {
		Pipeline: Manual,
		Stages: [Manual],
	},
);

impl RegenerateStageEnum {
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
