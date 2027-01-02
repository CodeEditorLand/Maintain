//! # Build::Pipeline::StageDescriptor::Descriptors: the one authored semantic
//! stage descriptor table in declaration order

/// The one authored semantic stage descriptor table, in declaration order.
pub(crate) const Const: &[StageDescriptor] = &[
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

		Command: "Target/debug/Maintain.exe Codegen <Operation> for every Registry::Codegen::Table::VerbTable::Operations::Const entry, in order (no Codegen All spelling exists)",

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
		Stage: Stage::RegistryProjectionPublish,

		ID: "registry-projection-publish",

		Label: "Maintain Registry Projection",

		Owner: "Element/Maintain/Configuration/Source/Registry/Projection.rs",

		Command: "in-process: Registry::Projection::Publish(<Root>)",

		Green: "the DerivedGenerationRegistry rows are published and current",

		Red: "Registry projection publish failure",

		Dependencies: &[Stage::Derivations, Stage::StateAuthorityPublish],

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
		Stage: Stage::StoreCompact,

		ID: "store-compact",

		Label: "Maintain Store Compact",

		Owner: "Substrate/Store/Source/Derived/Compact.rs",

		Command: "in-process: Store::Derived::Compact::Fn(<Root>/Target/Knowledge.redb)",

		Green: "the Knowledge store is compacted (or absent: no-op) before Gate::Fn",

		Red: "compaction refusal for an existing Knowledge store",

		Dependencies: &[Stage::RegistryProjectionPublish],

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
		Stage: Stage::Manual,

		ID: "manual",

		Label: "Maintain Manual",

		Owner: "Element/Maintain/Manual/Source/Run.rs",

		Command: "Target/debug/Maintain.exe Manual",

		Green: "exit 0; the generated manual is written and Manual --Check reports current",

		Red: "manual render/write failure or Manual --Check difference",

		Dependencies: &[Stage::Gate],

		Inputs: &[
			"Element/Maintain/Manual/Source/**",
			"Element/Maintain/Configuration/Source/Manual/**",
			".config/land/profiles.toml",
			crate::Configuration::Load::Config_File,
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

use crate::Build::Pipeline::{
	Stage::Enum as Stage,
	StageDescriptor::Struct as StageDescriptor,
};
