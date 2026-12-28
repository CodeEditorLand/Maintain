//! # Regenerate::Stage: the closed ordered post-hold pipeline stages
//!
//! ## Contract
//!
//! - `Enum`: the eight stages in execution order. `All()` returns that order
//!   once; no second list exists.
//! - `Label`, `Owner`, `Command`, `Green`, `Red`: the exact command and
//!   expected green/red states for one stage, used by `Regenerate --DryRun` and
//!   the task report.
//! - `MUST` keep `Rest Inspect Fact` as the historical label of the owner
//!   `Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact.rs`; its exact CLI
//!   spelling is `Rest.exe Fact` with working directory `Element/Rest`.
//! - `MUST` keep `Maintain Codegen` as the All pass over
//!   `Codegen::Engine::All::Operations::Const`; there is no `Codegen All` clap
//!   spelling.

/// One stage in the ordered post-hold regeneration pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {

	/// Run `Rest Fact` and publish the typed fact rows.
	RestInspectFact,

	/// Run every code generator in `Codegen::Engine::All`.
	MaintainCodegen,

	/// Emit every non-`BuildOnly` catalog derivation in producer order.
	MaintainDerivations,

	/// Write and publish the generated-artifact provenance ledger.
	MaintainProvenance,

	/// Run the shared-model, generation and derivation gate harness.
	MaintainGate,

	/// Refresh `Element/Exchange/Configuration/Generated/Generation.json`.
	ExchangeGeneration,

	/// Refresh the implementation-state ledger.
	MaintainImplementation,

	/// Refresh the generated build manual.
	MaintainManual,
}

impl Enum {

	/// Every stage in the one post-hold order.
	pub const fn All() -> [Self; 8] {
		[
			Self::RestInspectFact,

			Self::MaintainCodegen,

			Self::MaintainDerivations,

			Self::MaintainProvenance,

			Self::MaintainGate,

			Self::ExchangeGeneration,

			Self::MaintainImplementation,

			Self::MaintainManual,
		]
	}

	/// One-based position in the pipeline.
	pub const fn Order(&self) -> u8 {
		match self {
			Self::RestInspectFact => 1,

			Self::MaintainCodegen => 2,

			Self::MaintainDerivations => 3,

			Self::MaintainProvenance => 4,

			Self::MaintainGate => 5,

			Self::ExchangeGeneration => 6,

			Self::MaintainImplementation => 7,

			Self::MaintainManual => 8,
		}
	}

	/// The human-readable stage label.
	pub const fn Label(&self) -> &'static str {
		match self {
			Self::RestInspectFact => "Rest Inspect Fact",

			Self::MaintainCodegen => "Maintain Codegen",

			Self::MaintainDerivations => "Maintain Derivations",

			Self::MaintainProvenance => "Maintain Provenance",

			Self::MaintainGate => "Maintain Gate",

			Self::ExchangeGeneration => "Exchange Generation",

			Self::MaintainImplementation => "Maintain Implementation",

			Self::MaintainManual => "Maintain Manual",
		}
	}

	/// The source owner that implements the stage.
	pub const fn Owner(&self) -> &'static str {
		match self {
			Self::RestInspectFact => {
				"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact.rs"
			},

			Self::MaintainCodegen => {
				"Element/Maintain/Configuration/Source/Codegen/Engine/All/Fn.rs"
			},

			Self::MaintainDerivations => {
				"Element/Maintain/Configuration/Source/Derivation/Catalog.rs"
			},

			Self::MaintainProvenance => {
				"Element/Maintain/Configuration/Source/Provenance/Run.rs"
			},

			Self::MaintainGate => {
				"Element/Maintain/Configuration/Source/Gate.rs"
			},

			Self::ExchangeGeneration => {
				"Element/Exchange/Configuration/Source/Generation.rs"
			},

			Self::MaintainImplementation => {
				"Element/Maintain/Configuration/Source/Derive/Implementation/Derive/Write.rs"
			},

			Self::MaintainManual => {
				"Element/Maintain/Configuration/Source/Manual/Run.rs"
			},
		}
	}

	/// The exact standalone command for this stage.
	pub const fn Command(&self) -> &'static str {
		match self {
			Self::RestInspectFact => {
				"Element/Rest/Target/debug/Rest.exe Fact (working directory Element/Rest)"
			},

			Self::MaintainCodegen => {
				"Target/debug/Maintain.exe Codegen <Operation> for every Codegen::Engine::All::Operations::Const entry, in order (no Codegen All spelling exists)"
			},

			Self::MaintainDerivations => {
				"Target/debug/Maintain.exe Derivations Emit"
			},

			Self::MaintainProvenance => "Target/debug/Maintain.exe Provenance",

			Self::MaintainGate => "Target/debug/Maintain.exe Gate",

			Self::ExchangeGeneration => {
				"Target/debug/Exchange.exe Generation --Root <Land>"
			},

			Self::MaintainImplementation => {
				"Target/debug/Maintain.exe Implementation"
			},

			Self::MaintainManual => "Target/debug/Maintain.exe Manual",
		}
	}

	/// What a green result proves.
	pub const fn Green(&self) -> &'static str {
		match self {
			Self::RestInspectFact => {
				"exit 0; typed rows are published to Target/Knowledge.redb and Maintain Facts reports current"
			},

			Self::MaintainCodegen => {
				"every generator exits 0 and Maintain Codegen <Operation> --Check reports no difference"
			},

			Self::MaintainDerivations => {
				"every domain emits or is current and Derivations Check prints derivations: current"
			},

			Self::MaintainProvenance => {
				"exit 0; the provenance ledger is written and Provenance --Check has no findings"
			},

			Self::MaintainGate => "every Gate::Fn outcome has Passed=true",

			Self::ExchangeGeneration => {
				"exit 0; Element/Exchange/Configuration/Generated/Generation.json equals Exchange::Generation::Write"
			},

			Self::MaintainImplementation => {
				"exit 0; the implementation ledger is written and Implementation --Check reports current"
			},

			Self::MaintainManual => {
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

			Self::MaintainCodegen => {
				"any generator refusal or Codegen --Check difference"
			},

			Self::MaintainDerivations => {
				"any domain Emit failure or stale/missing artifact"
			},

			Self::MaintainProvenance => {
				"provenance write or derivation failure"
			},

			Self::MaintainGate => {
				"any failed Gate outcome; the refusal names every failed outcome"
			},

			Self::ExchangeGeneration => {
				"missing Exchange binary or non-zero Exchange Generation exit"
			},

			Self::MaintainImplementation => {
				"implementation derivation or write failure"
			},

			Self::MaintainManual => {
				"manual render/write failure or Manual --Check difference"
			},
		}
	}
}
