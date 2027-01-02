//! # GeneratorRegistry::Artifact::Other_Artifacts: committed extra artifact rows
//!
//! ## Contract
//!
//! - `Fn`: committed extra artifact rows.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Artifact`; the parent owns the shared contract.

/// Declared artifact families that are not catalog derivations.
pub fn Fn() -> &'static [Extra_Artifact] {
	static ROWS: &[Extra_Artifact] = &[
		Extra_Artifact {
			Order: 3,

			Ledger: Ledger_Row {
				ID: "Maintain.Template",

				Domain: "Maintain",

				Producer: "Maintain Template",

				Source: "Element/Maintain/Configuration/Source/Template/Run/Fn.rs",

				Version: "1.0.0",

				Schema: "Land.Template/1",

				Certificate: "",

				Inputs: &[
					".config/land/profiles.toml",
					"Element/Maintain/Configuration/Source/Template",
					"Element/Maintain/TemplateCore/Source",
					".vscode/land-config.json",
				],

				Outputs: &[
					".config/land/generated/Profile_Descriptors.rs",
					".config/land/generated/pairings.toml",
					".config/land/generated/aliases.toml",
					".config/land/generated/profiles",
					".npmrc",
					".cargo/config.toml",
					"Element/README.md",
					".env.Land*",
					".vscode/land-config.json",
					".gitignore",
					".prettierignore",
					"rustfmt.toml",
					".vscode/settings.json",
				],

				Regen: "cargo run -q -p Maintain -- Template",

				Policy: "CheckedIn",

				Certificate_Policy: "GateOnly",

				Gate: "TemplateCheck",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Template/Run/Fn.rs",
					"Element/Maintain/Configuration/Source/Template/Profiles/Render/Descriptors.rs",
					"Element/Maintain/Format/Source/Exclusion/Render.rs",
					"Element/Maintain/Configuration/Source/Template/EnvironmentLayerDescriptor/Render.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
		Extra_Artifact {
			Order: 8,

			Ledger: Ledger_Row {
				ID: "Rest.Fact.TauriConfig",

				Domain: "Rest",

				Producer: "Rest::Fact::Upstream::TauriConfig",

				Source: "Element/Rest/Configuration/Source/Fact/Upstream/TauriConfig.rs",

				Version: "1.0.0",

				Schema: "Rest.Fact.TauriConfig/1",

				Certificate: "",

				Inputs: &["Element/Mountain/tauri.conf.json"],

				Outputs: &["Target/Knowledge.redb#Upstream.TauriConfig"],

				Regen: "cargo run -q -p Maintain -- Facts",

				Policy: "BuildOnly",

				Certificate_Policy: "GateOnly",

				Gate: "derivations",

				Renderers: &[
					"Element/Rest/Configuration/Source/Fact/Upstream/TauriConfig.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
		Extra_Artifact {
			Order: 26,

			Ledger: Ledger_Row {
				ID: "Common.Build.Projections",

				Domain: "Common",

				Producer: "Common Build",

				Source: "Element/Common/Configuration/Build.rs",

				Version: "1",

				Schema: "Land.Common.Build/1",

				Certificate: "",

				Inputs: &[
					"Substrate/Hosted/Source/ErrorTaxonomy.rs",
					"Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs",
					"Element/Common/Configuration/Source/Provider/Registration.rs",
					"Element/Common/Configuration/Source/Communication/Transport/Policy.rs",
					"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
				],

				Outputs: &[
					"Element/Common/Configuration/Source/Generated/ErrorTaxonomy.rs",
					"Element/Common/Configuration/Source/Generated/TelemetrySchema.rs",
					"Element/Common/Configuration/Source/Generated/ProviderRegistration.rs",
					"Element/Common/Configuration/Source/Generated/TransportPolicy.rs",
					"Element/Common/TypeScript/Generated/TelemetrySchema.ts",
					"Element/Common/TypeScript/Generated/TelemetrySchema/Constants.ts",
					"Element/Common/TypeScript/Generated/ProviderRegistration/ProviderRegistration.ts",
					"Element/Common/TypeScript/Generated/TransportPolicy.ts",
					"Element/Common/TypeScript/Generated/TransportPolicy/Constants.ts",
					"Element/Common/TypeScript/Generated/TransportPolicy/Policy.ts",
					"Element/Common/TypeScript/Function/ErrorTaxonomy.ts",
					"Element/Common/TypeScript/Function/ErrorTaxonomy/Constants.ts",
				],

				Regen: "cargo build -p Common",

				Policy: "CheckedIn",

				Certificate_Policy: "GateOnly",

				Gate: "ownership",

				Renderers: &[
					"Element/Common/Configuration/Build.rs",
					"Substrate/Hosted/Source/ErrorTaxonomy.rs",
					"Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs",
					"Element/Common/Configuration/Source/Provider/Registration.rs",
					"Element/Common/Configuration/Source/Communication/Transport/Policy.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},
		Extra_Artifact {
			Order: 29,

			Ledger: Ledger_Row {
				ID: "Mountain.ReactorConformance",

				Domain: "Mountain",

				Producer: "Mountain ReactorConformance",

				Source: "Element/Mountain/Configuration/Source/IPC/ReactorConformance/Report/Export.rs",

				Version: "3",

				Schema: "Land.Derived.ReactorConformanceCertificate/2",

				Certificate: "",

				Inputs: &[
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance.rs",
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Report.rs",
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Report/Export.rs",
				],

				Outputs: &[
					"Target/Knowledge.redb#DerivedReactorConformanceCertificate",
				],

				Regen: "LAND_CONFORMANCE_WRITE=1 cargo test -p Mountain --offline --lib --features ReactorBackend ReactorConformance -- IPC::ReactorConformance",

				Policy: "BuildOnly",

				Certificate_Policy: "GateOnly",

				Gate: "ownership",

				Renderers: &[
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Report/Export.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
		Extra_Artifact {
			Order: 33,

			Ledger: Ledger_Row {
				ID: "Rest.Fact.Upstream.Contribution",

				Domain: "Rest",

				Producer: "Rest Fact",

				Source: "Element/Rest/Configuration/Source/Fact/Upstream/Contribution/Projection.rs",

				Version: "1",

				Schema: "Land.Rest.Fact.Contribution/1",

				Certificate: "",

				Inputs: &[
					"Target/Knowledge.redb#Upstream.Contribution",
					"Element/Rest/Configuration/Source/Fact/Upstream/Contribution.rs",
				],

				Outputs: &[
					"Element/Mountain/Configuration/Generated/ConfigurationModel.rs",
					"Element/Mountain/Configuration/Generated/ContributionRegistry.rs",
					"Element/Sky/Source/Generated/ContributionRegistry.ts",
					"Target/Knowledge.redb#DerivedContributionRegistry",
					"Target/Knowledge.redb#DerivedConfigurationModel",
				],

				Regen: "cargo run -q -p Maintain -- Facts",

				Policy: "Mixed",

				Certificate_Policy: "GateOnly",

				Gate: "facts",

				Renderers: &[
					"Element/Rest/Configuration/Source/Fact/Upstream/Contribution/Projection.rs",
					"Element/Rest/Configuration/Source/Fact/Upstream/Contribution/ConfigurationModel.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},
		Extra_Artifact {
			Order: 38,

			Ledger: Ledger_Row {
				ID: "Mountain.Consumer.RestConfigurationModel",

				Domain: "Mountain",

				Producer: "Mountain Consumer RestConfigurationModel",

				Source: "Element/Mountain/Configuration/Source/Library.rs",

				Version: "1",

				Schema: "Land.Mountain.Consumer/1",

				Certificate: "",

				Inputs: &[
					"Element/Mountain/Configuration/Generated/ConfigurationModel.rs",
					"Element/Mountain/Configuration/Generated/Transport/Manifest.rs",
					"Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs",
					"Element/Mountain/Configuration/Generated/FeatureCore/Manifest.rs",
					"Element/Mountain/Configuration/Generated/Fact/Keys.rs",
					"Element/Mountain/Configuration/Generated/Fact/VSCodeAPI.rs",
					"Element/Mountain/Configuration/Generated/Fact/VSCodeDts.rs",
					"Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.rs",
					"Element/Mountain/Configuration/Generated/Asset/Tables.rs",
					"Element/Mountain/Configuration/Generated/IPC/CommandWire.rs",
				],

				Outputs: &[],

				Regen: "cargo build -p Mountain",

				Policy: "DirectiveOnly",

				Certificate_Policy: "DirectiveOnly",

				Gate: "ownership",

				Renderers: &[
					"Element/Mountain/Configuration/Source/Library.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
		Extra_Artifact {
			Order: 39,

			Ledger: Ledger_Row {
				ID: "Mountain.Consumer.RestContributionRegistry",

				Domain: "Mountain",

				Producer: "Mountain Consumer RestContributionRegistry",

				Source: "Element/Mountain/Configuration/Source/Command/Registry.rs",

				Version: "1",

				Schema: "Land.Mountain.Consumer/1",

				Certificate: "",

				Inputs: &[
					"Element/Mountain/Configuration/Generated/ContributionRegistry.rs",
					"Element/Mountain/Configuration/Generated/Rest/Commands.rs",
				],

				Outputs: &[],

				Regen: "cargo build -p Mountain",

				Policy: "DirectiveOnly",

				Certificate_Policy: "DirectiveOnly",

				Gate: "ownership",

				Renderers: &[
					"Element/Mountain/Configuration/Source/Command/Registry.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
		Extra_Artifact {
			Order: 40,

			Ledger: Ledger_Row {
				ID: "Mountain.Consumer.RestVSCodeFacts",

				Domain: "Mountain",

				Producer: "Mountain Consumer RestVSCodeFacts",

				Source: "Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Providers/Catalog.rs",

				Version: "1",

				Schema: "Land.Mountain.Consumer/1",

				Certificate: "",

				Inputs: &[
					"Element/Mountain/Configuration/Generated/Fact/VSCodeAPI.rs",
					"Element/Mountain/Configuration/Generated/Fact/VSCodeDts.rs",
				],

				Outputs: &[],

				Regen: "cargo build -p Mountain",

				Policy: "DirectiveOnly",

				Certificate_Policy: "DirectiveOnly",

				Gate: "ownership",

				Renderers: &[
					"Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Providers/Catalog.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
		Extra_Artifact {
			Order: 41,

			Ledger: Ledger_Row {
				ID: "Rest.Fact.Upstream.VSCodeSchema",

				Domain: "Rest",

				Producer: "Rest Inspect Fact",

				Source: "Element/Rest/Configuration/Source/Fact/Upstream/VSCodeSchema/Write.rs",

				Version: "1",

				Schema: "Land.Rest.Fact.VSCodeSchema/1",

				Certificate: "",

				Inputs: &[
					"Element/Rest/Configuration/Source/Fact/Upstream/VSCodeSchema/Write.rs",
					"Target/Knowledge.redb#Upstream.VSCodeAPI",
					"Target/Knowledge.redb#Upstream.VSCodeDTS",
					"Target/Knowledge.redb#Upstream.VSCodeDTSSurface",
				],

				Outputs: &[
					"Element/Mountain/Configuration/Generated/Fact/VSCodeAPI.rs",
					"Element/Mountain/Configuration/Generated/Fact/VSCodeDts.rs",
				],

				Regen: "cargo run -q -p Maintain -- Facts",

				Policy: "CheckedIn",

				Certificate_Policy: "GateOnly",

				Gate: "facts",

				Renderers: &[
					"Element/Rest/Configuration/Source/Fact/Upstream/VSCodeSchema/Write.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},
		Extra_Artifact {
			Order: 42,

			Ledger: Ledger_Row {
				ID: "Maintain.Registry",

				Domain: "Maintain",

				Producer: "Maintain Registry",

				Source: "Element/Maintain/Configuration/Source/Registry/Projection.rs",

				Version: "1",

				Schema: "Land.Derived.GenerationRegistry/1",

				Certificate: "",

				Inputs: &[
					"Element/Maintain/Configuration/Source/Registry.rs",
					"Element/Maintain/Configuration/Source/Registry",
					"Element/Maintain/Configuration/Source/Registry/Projection.rs",
					"Element/Maintain/GeneratorRegistry/Source",
				],

				Outputs: &["Target/Knowledge.redb#DerivedGenerationRegistry"],

				Regen: "cargo run -q -p Maintain -- Build --Profile debug-mountain",

				Policy: "BuildOnly",

				Certificate_Policy: "GateOnly",

				Gate: "derivations",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Registry/Projection.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
	];

	ROWS
}

use crate::Artifact::Extra_Artifact::Struct as Extra_Artifact;
use crate::Generator::Language::Enum as Language;
use crate::Ledger::Ledger_Row::Struct as Ledger_Row;
use crate::Generator::Mechanism::Enum as Mechanism;
