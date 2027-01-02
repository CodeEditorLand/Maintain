//! # GeneratorRegistry::Derivation::Derivations: committed derivation rows with generator-section projection
//!
//! ## Contract
//!
//! - `Fn`: committed derivation rows with generator-section projection.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Derivation`; the parent owns the shared contract.

/// Every catalog derivation in `Catalog::All` order.
pub fn Fn() -> &'static [Derivation] {
	static AUTHORED: &[Derivation] = &[
		Derivation {
			ID: "Maintain.FactKeys",

			Version: "1",

			Description: "Derived SCM and language-feature key tables plus certificate",

			Verb: "FactKeys",

			Section: Section::Artifacts,

			Artifact_Order: Some(1),

			Ledger: Ledger_Row {
				ID: "Maintain.Derive.FactKeys",

				Domain: "Maintain",

				Producer: "Maintain FactKeys",

				Source: "Element/Maintain/DeriveFactKeys/Source/FactKeys/Compute.rs",

				Version: "1.0.0",

				Schema: "Land.Certificate/1",

				Certificate: "Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json",

				Inputs: &[
					"Target/Knowledge.redb#Upstream.VSCodeProtocol",
					"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguageFeatures/Routing/Route.rs",
				],

				Outputs: &[
					"Element/Mountain/Configuration/Generated/Fact/Keys.rs",
					"Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json",
				],

				Regen: "cargo run -q -p Maintain -- FactKeys",

				Policy: "CheckedIn",

				Certificate_Policy: "Canonical",

				Gate: "fact-keys",

				Renderers: &[
					"Element/Maintain/DeriveFactKeys/Source/FactKeys/Compute.rs",
					"Element/Maintain/DeriveFactKeys/Source/FactKeys/Render.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},
		Derivation {
			ID: "Maintain.KnowledgeDCE",

			Version: "knowledge-dce/5",

			Description: "Knowledge-driven per-profile/overlay DCE plan, certificate and dispatch helper",

			Verb: "KnowledgeDCE",

			Section: Section::Artifacts,

			Artifact_Order: Some(2),

			Ledger: Ledger_Row {
				ID: "Maintain.KnowledgeDCE",

				Domain: "Maintain",

				Producer: "Maintain KnowledgeDCE",

				Source: "Element/Maintain/Configuration/Source/KnowledgeDCE/Run.rs",

				Version: "5.0.0",

				Schema: "Land.Certificate/1",

				Certificate: ".config/land/generated/knowledge-dce/Certificate.json",

				Inputs: &[
					".config/land/generated/Profile_Descriptors.rs",
					".config/land/generated/profiles",
					"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",
					"Target/Knowledge.redb#Upstream.FactScan",
					"Element/Wind/Source/Configuration/Route/Value/Overlays.ts",
					"Element/Wind/Source/IPC/Channel.Table.ts",
					"Element/Wind/Source/IPC/ChannelRouteMap.ts",
					"Element/Wind/Source/Service/TauriMainProcessService/Tier/_IsMountainOwnedRoute.ts",
					"Element/Wind/Source/Shim/Type/ShimLevel.ts",
					"Element/Wind/Source/Utility/Tier.ts",
				],

				Outputs: &[
					".config/land/generated/knowledge-dce/Certificate.json",
					"Element/Wind/Source/Service/TauriMainProcessService/Tier/Generated/RouteDispatch.ts",
					"Target/Knowledge.redb#DerivedKnowledgeDCEPlan",
					"Target/Knowledge.redb#DerivedKnowledgeDCEState",
				],

				Regen: "cargo run -q -p Maintain -- KnowledgeDCE",

				Policy: "Mixed",

				Certificate_Policy: "Canonical",

				Gate: "knowledge-dce",

				Renderers: &[
					"Element/Maintain/Configuration/Source/KnowledgeDCE/Run.rs",
					"Element/Maintain/Configuration/Source/KnowledgeDCE/Render.rs",
				],

				Mechanism: Mechanism::Syntactic,

				Language: Language::TypeScript,
			},
		},
		Derivation {
			ID: "Maintain.ServiceGraph",

			Version: "1",

			Description: "Static workbench DI, service bag and Tauri state graph",

			Verb: "ServiceGraph",

			Section: Section::Artifacts,

			Artifact_Order: Some(10),

			Ledger: Ledger_Row {
				ID: "Maintain.ServiceGraph",

				Domain: "Maintain",

				Producer: "Maintain ServiceGraph",

				Source: "Element/Maintain/Configuration/Source/Derivation/ServiceGraph.rs",

				Version: "1",

				Schema: "Land.Certificate/1",

				Certificate: "",

				Inputs: &[
					"Dependency/Microsoft/Dependency/Editor/src",
					"Element/Sky/Source",
					"Element/Wind/Source",
					"Element/Mountain/Configuration/Source",
					"Target/Knowledge.redb#Contract.Service",
					"Target/Knowledge.redb#Projection.Consumer",
					"Element/Rest/Generated/Fact",
				],

				Outputs: &[],

				Regen: "cargo run -q -p Maintain -- ServiceGraph",

				Policy: "DirectiveOnly",

				Certificate_Policy: "DirectiveOnly",

				Gate: "service-graph",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Derivation/ServiceGraph.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
		Derivation {
			ID: "Maintain::FeatureMatrix",

			Version: "feature-matrix/2",

			Description: "Thin feature-gate x VS Code knowledge view over the canonical FeatureCore graph and certificate",

			Verb: "FeatureMatrix",

			Section: Section::Artifacts,

			Artifact_Order: Some(5),

			Ledger: Ledger_Row {
				ID: "Maintain.FeatureMatrix",

				Domain: "Maintain",

				Producer: "Maintain FeatureMatrix",

				Source: "Element/Maintain/Configuration/Source/FeatureMatrix/Derive.rs",

				Version: "feature-matrix/2",

				Schema: "Land.Certificate/1",

				Certificate: ".config/land/generated/feature-matrix/Certificate.json",

				Inputs: &[
					".config/land/profiles.toml",
					".config/land/generated/pairings.toml",
					".config/land/generated/Profile_Descriptors.rs",
					"Element/Mountain/Cargo.toml",
					".config/land/generated/profiles",
					"Element/Maintain/Configuration/Source/FeatureCore",
					"Element/Maintain/FeatureCore/Source",
					"Element/Maintain/Configuration/Source/FeatureMatrix",
					"Element/Maintain/FeatureMatrix/Source",
					"Element/Mountain/Configuration/Source",
					"Target/Knowledge.redb#Upstream.VSCodeAPI",
				],

				Outputs: &[
					".config/land/generated/feature-matrix/Certificate.json",
				],

				Regen: "cargo run -q -p Maintain -- FeatureMatrix",

				Policy: "CheckedIn",

				Certificate_Policy: "Canonical",

				Gate: "FeatureMatrixCheck",

				Renderers: &[
					"Element/Maintain/Configuration/Source/FeatureMatrix/Derive.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
		Derivation {
			ID: "Maintain.FeatureCore",

			Version: "feature-core/4",

			Description: "Unified feature core and graph owner: canonical feature/capability registry, per-profile snapshots, FeatureGraph redb rows and generated runtime table/defines",

			Verb: "FeatureCore",

			Section: Section::Artifacts,

			Artifact_Order: Some(6),

			Ledger: Ledger_Row {
				ID: "Maintain.FeatureCore",

				Domain: "Maintain",

				Producer: "Maintain FeatureCore",

				Source: "Element/Maintain/Configuration/Source/FeatureCore/Derive.rs",

				Version: "feature-core/4",

				Schema: "Land.Certificate/1",

				Certificate: ".config/land/generated/feature-core/Certificate.json",

				Inputs: &[
					".config/land/profiles.toml",
					".config/land/generated/pairings.toml",
					".config/land/generated/Profile_Descriptors.rs",
					"Element/Mountain/Cargo.toml",
					"Element/Rest/Cargo.toml",
					"Element/Maintain/Cargo.toml",
					"Element/Air/Cargo.toml",
					".config/land/generated/profiles",
					"Element/Maintain/Configuration/Source/FeatureCore",
					"Element/Maintain/FeatureCore/Source",
					"Element/Maintain/DeriveTransport/Source",
					"Element/Common/Configuration/Source/Surface",
					"Element/Common/Configuration/Source/Surface.rs",
					"Element/Common/Configuration/Source/Provider",
					"Element/Common/Configuration/Source/ObjectOwnership",
					"Target/Knowledge.redb#Upstream.EffectClaim",
					"Target/Knowledge.redb#Upstream.EffectClaimSnapshot",
					"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",
				],

				Outputs: &[
					".config/land/generated/feature-core/Certificate.json",
					"Element/Mountain/Configuration/Generated/FeatureCore/Manifest.rs",
					"Element/Sky/Source/Generated/FeatureCore/Defines.ts",
					"Element/Common/TypeScript/Generated/FeatureCore/Capability.ts",
					"Element/Common/TypeScript/Generated/FeatureCore/Runtime.ts",
					"Element/Mountain/Configuration/Generated/FeatureCore/ServicePlan.rs",
					"Element/Common/TypeScript/Generated/FeatureCore/ServicePlan.ts",
					"Element/Mountain/Configuration/Generated/FeatureCore/ProfileSurfaces.rs",
					"Element/Common/TypeScript/Generated/FeatureCore/ProfileSurfaces.ts",
					"Target/Knowledge.redb#DerivedFeatureGraph",
				],

				Regen: "cargo run -q -p Maintain -- FeatureCore",

				Policy: "Mixed",

				Certificate_Policy: "Canonical",

				Gate: "FeatureCoreCheck",

				Renderers: &[
					"Element/Maintain/Configuration/Source/FeatureCore/Derive.rs",
					"Element/Maintain/Configuration/Source/FeatureCore/Render.rs",
					"Element/Maintain/Configuration/Source/FeatureCore/ProfileSurfaces.rs",
					"Element/Maintain/Configuration/Source/FeatureCore/ServicePlan.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},
		Derivation {
			ID: "Maintain.FeatureConformance",

			Version: "feature-conformance/2",

			Description: "Feature x strategy x flavor conformance view over the canonical FeatureCore graph: 96 profiles across Legacy/Reactor x 8 flavors, omission policy, parity, behavior-loss baseline and fork gate",

			Verb: "FeatureConformance",

			Section: Section::Artifacts,

			Artifact_Order: Some(7),

			Ledger: Ledger_Row {
				ID: "Maintain.FeatureConformance",

				Domain: "Maintain",

				Producer: "Maintain FeatureConformance",

				Source: "Element/Maintain/Configuration/Source/FeatureConformance/Derive.rs",

				Version: "feature-conformance/2",

				Schema: "Land.Certificate/1",

				Certificate: ".config/land/generated/feature-conformance/Certificate.json",

				Inputs: &[
					".config/land/profiles.toml",
					".config/land/generated/pairings.toml",
					".config/land/generated/Profile_Descriptors.rs",
					"Element/Mountain/Cargo.toml",
					"Element/Rest/Cargo.toml",
					"Element/Maintain/Cargo.toml",
					"Element/Air/Cargo.toml",
					".config/land/generated/profiles",
					"Element/Maintain/Configuration/Source/FeatureCore",
					"Element/Maintain/FeatureCore/Source",
					"Element/Maintain/Configuration/Source/FeatureConformance",
					"Element/Maintain/Configuration/FeatureConformance/Baseline.rs",
				],

				Outputs: &[
					".config/land/generated/feature-conformance/Report.md",
					".config/land/generated/feature-conformance/Certificate.json",
				],

				Regen: "cargo run -q -p Maintain -- FeatureConformance",

				Policy: "CheckedIn",

				Certificate_Policy: "Canonical",

				Gate: "FeatureConformanceGate",

				Renderers: &[
					"Element/Maintain/Configuration/Source/FeatureConformance/Derive.rs",
					"Element/Maintain/Configuration/Source/FeatureConformance/Render.rs",
				],

				Mechanism: Mechanism::Report,

				Language: Language::Other,
			},
		},
		Derivation {
			ID: "Maintain.FeatureCoverage",

			Version: "feature-coverage/1",

			Description: "Automatic feature/capability taxonomy and per-profile coverage cells from upstream facts and typed policy/resolution rows",

			Verb: "FeatureCoverage",

			Section: Section::Artifacts,

			Artifact_Order: Some(8),

			Ledger: Ledger_Row {
				ID: "Maintain.FeatureCoverage",

				Domain: "Maintain",

				Producer: "Maintain FeatureCoverage",

				Source: "Element/Maintain/Configuration/Source/FeatureCoverage/Derive.rs",

				Version: "feature-coverage/1",

				Schema: "Land.Certificate/1",

				Certificate: ".config/land/generated/feature-coverage/Certificate.json",

				Inputs: &[
					"Element/Maintain/FeatureCoverage",
					"Element/Maintain/Configuration/Source/FeatureCoverage",
					"Element/Maintain/Configuration/Source/FeatureCoverage.rs",
					"Element/Rest/Configuration/Source/Fact/Upstream/FeatureArea",
					"Element/Common/Configuration/Source/Disable",
					"Element/Rest/Configuration/Source/Exclude",
					"Element/Maintain/Configuration/Source/FeatureCore",
					"Element/Maintain/FeatureCore/Source",
					"Target/Knowledge.redb#Upstream.FeatureArea",
					"Target/Knowledge.redb#DerivedFeatureArea",
					"Target/Knowledge.redb#DerivedFeatureCoverage",
					"Target/Knowledge.redb#DerivedSurface",
					"Target/Knowledge.redb#DerivedContainer",
				],

				Outputs: &[
					".config/land/generated/feature-coverage/Certificate.json",
					"Target/Knowledge.redb#DerivedFeatureArea",
					"Target/Knowledge.redb#DerivedFeatureCoverage",
				],

				Regen: "cargo run -q -p Maintain -- FeatureCoverage",

				Policy: "Mixed",

				Certificate_Policy: "Canonical",

				Gate: "FeatureCoverageCheck",

				Renderers: &[
					"Element/Maintain/Configuration/Source/FeatureCoverage/Derive.rs",
					"Element/Maintain/Configuration/Source/FeatureCoverage/Render.rs",
					"Element/Maintain/Configuration/Source/FeatureCoverage/Validate.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
		Derivation {
			ID: "Store.Freeze.Platform",

			Version: "1",

			Description: "Platform flag freeze for the build target and resolved environment",

			Verb: "Derivations",

			Section: Section::Artifacts,

			Artifact_Order: Some(11),

			Ledger: Ledger_Row {
				ID: "Store.Freeze.Platform",

				Domain: "Store",

				Producer: "Store.Build.Freeze.Platform",

				Source: "Substrate/Store/Source/Build/Freeze/Platform/Derivation.rs",

				Version: "1",

				Schema: "Land.Certificate/1",

				Certificate: ".config/land/generated/platform-freeze/Certificate.json",

				Inputs: &[
					"Dependency/Microsoft/Dependency/Editor/src/vs/base/common/platform.ts",
				],

				Outputs: &[
					".config/land/generated/platform-freeze/Certificate.json",
				],

				Regen: "cargo run -q -p Maintain -- Derivations Emit --Only Store.Freeze.Platform",

				Policy: "BuildOnly",

				Certificate_Policy: "Canonical",

				Gate: "derivations",

				Renderers: &[
					"Substrate/Store/Source/Build/Freeze/Platform/Derivation.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
		Derivation {
			ID: "tools.tauri-surface",

			Version: "2",

			Description: "Tauri command/ACL/CSP/MIME surface, aggregate default artifacts and per-profile least-privilege capability/permission/CSP projection",

			Verb: "Tools",

			Section: Section::Artifacts,

			Artifact_Order: Some(4),

			Ledger: Ledger_Row {
				ID: "Maintain.Tools.TauriSurface",

				Domain: "Maintain",

				Producer: "Maintain Tools TauriSurface",

				Source: "Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",

				Version: "1.0.0",

				Schema: "Land.Certificate/1",

				Certificate: "Element/Mountain/Configuration/Generated/Tauri/Certificate.json",

				Inputs: &[
					"Element/Mountain/Configuration/TauriSecurity.json",
					"Element/Mountain/Configuration/Source/Binary/Main/Entry/Window/Build.rs",
					"Element/Mountain/tauri.conf.json",
					"Element/Mountain/Configuration/Source",
					"Element/Sky/Source",
					"Element/Wind/Source",
					"Element/Rest/Configuration/Source",
					"Element/Common/Configuration/Source",
					"Element/Cocoon/Source",
					"Substrate/Hosted/Source/MIME/FromExtension.rs",
					".config/land/profiles.toml",
					".config/land/generated/pairings.toml",
					".config/land/generated/Profile_Descriptors.rs",
					".config/land/generated/profiles",
					"Element/Mountain/Cargo.toml",
					"Element/Maintain/CodegenTier/Source/Output/Tier/CargoFeatures.rs",
					"Element/Maintain/CodegenTier/Source/Output/Tier/Table/Capabilities.rs",
					"Element/Mountain/Configuration/Generated/Transport/Manifest.rs",
				],

				Outputs: &[
					"Element/Mountain/Configuration/Generated/Tauri/Security.rs",
					"Element/Mountain/Configuration/Generated/Tauri/SecurityProfiles.rs",
					"Element/Mountain/Configuration/Generated/Tauri/Certificate.json",
					"Element/Mountain/permissions/default.toml",
					"Element/Mountain/permissions/profiles",
					"Element/Mountain/capabilities",
				],

				Regen: "cargo run -q -p Maintain -- Tools TauriSurface Generate",

				Policy: "CheckedIn",

				Certificate_Policy: "Canonical",

				Gate: "tauri-surface",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},
		Derivation {
			ID: "tools.build-config",

			Version: "1",

			Description: "Build configuration validator rows",

			Verb: "Tools",

			Section: Section::Artifacts,

			Artifact_Order: Some(12),

			Ledger: Ledger_Row {
				ID: "tools.build-config",

				Domain: "Maintain",

				Producer: "Maintain Tools BuildConfig",

				Source: "Element/Maintain/Configuration/Source/Tools/Derive.rs",

				Version: "1",

				Schema: "Land.Certificate/1",

				Certificate: "",

				Inputs: &[
					".cargo/config.toml",
					"Cargo.toml",
					"Element/Mountain/tauri.conf.json",
					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/TauriConfigOverride.rs",
					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/Execute.rs",
					"Element/Mountain/Composition/Configuration/Source/Tauri/Configure_Tauri.rs",
				],

				Outputs: &[],

				Regen: "cargo run -q -p Maintain -- Tools BuildConfig",

				Policy: "DirectiveOnly",

				Certificate_Policy: "DirectiveOnly",

				Gate: "build-config",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Tools/Derive.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
		Derivation {
			ID: "tools.nls",

			Version: "2",

			Description: "Localization validation rows and typed NLS package-bundle/locale projections (Rust and TypeScript)",

			Verb: "Tools",

			Section: Section::Artifacts,

			Artifact_Order: Some(13),

			Ledger: Ledger_Row {
				ID: "tools.nls",

				Domain: "Maintain",

				Producer: "Maintain Tools NLS",

				Source: "Element/Maintain/Configuration/Source/Tools/Derive.rs",

				Version: "2",

				Schema: "Land.Certificate/1",

				Certificate: "",

				Inputs: &[
					"Element/Rest/Target/Bundle",
					"Dependency/Microsoft/Dependency/Editor/build/lib/i18n.ts",
					"Dependency/Microsoft/Dependency/Editor/extensions/*/package.nls*.json",
					"Element/Maintain/ToolsCore/Source/NLS.rs",
					"Element/Maintain/ToolsCore/Source/NLS/Projection.rs",
					"Element/Maintain/Configuration/Source/Tools/Derive.rs",
					"Element/Common/Configuration/Source/Workbench/Localization/LocaleLabels.rs",
				],

				Outputs: &[
					"Element/Common/Configuration/Source/Generated/NLS/PackageBundles.rs",
					"Element/Common/Configuration/Source/Generated/NLS/Locales.rs",
					"Element/Sky/Source/Generated/NLS/PackageBundles.ts",
					"Element/Sky/Source/Generated/NLS/Locales.ts",
				],

				Regen: "cargo run -q -p Maintain -- Derivations Emit --Only tools.nls",

				Policy: "CheckedIn",

				Certificate_Policy: "GateOnly",

				Gate: "nls",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Tools/Derive.rs",
					"Element/Maintain/ToolsCore/Source/NLS/Projection.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},
		Derivation {
			ID: "Maintain.Provenance",

			Version: "1",

			Description: "Generated-artifact provenance manifest: versions, schemas, regeneration commands and content digests",

			Verb: "Provenance",

			Section: Section::Artifacts,

			Artifact_Order: Some(14),

			Ledger: Ledger_Row {
				ID: "Maintain.Provenance",

				Domain: "Maintain",

				Producer: "Maintain Provenance",

				Source: "Element/Maintain/Configuration/Source/Provenance/Domain.rs",

				Version: "1",

				Schema: "Land.Provenance/1",

				Certificate: "",

				Inputs: &[
					"Element/Maintain/Configuration/Source/Registry.rs",
					"Element/Maintain/Configuration/Source/Registry",
					"Element/Maintain/Configuration/Source/Provenance",
					"Element/Maintain/GeneratorRegistry/Source",
					"Element/Maintain/Generator/Source/Provenance",
				],

				Outputs: &["Target/Knowledge.redb#DerivedProvenanceLedger"],

				Regen: "cargo run -q -p Maintain -- Provenance",

				Policy: "BuildOnly",

				Certificate_Policy: "GateOnly",

				Gate: "provenance",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Provenance/Domain.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
		Derivation {
			ID: "Maintain.RestFacts",

			Version: "1",

			Description: "Rest fact snapshot derivation with freshness and auto-regeneration prelude",

			Verb: "Facts",

			Section: Section::Artifacts,

			Artifact_Order: Some(15),

			Ledger: Ledger_Row {
				ID: "Maintain.RestFacts",

				Domain: "Maintain",

				Producer: "Maintain.RestFacts",

				Source: "Element/Maintain/Configuration/Source/Derivation/RestFacts.rs",

				Version: "1",

				Schema: "Land.Certificate/1",

				Certificate: "",

				Inputs: &["Target/Knowledge.redb#Upstream.FactSnapshot"],

				Outputs: &[],

				Regen: "cargo build -p Rest --bin Rest; then run `Maintain Facts` (or `Rest.exe Fact` with working directory Element/Rest)",

				Policy: "DirectiveOnly",

				Certificate_Policy: "DirectiveOnly",

				Gate: "facts",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Derivation/RestFacts.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
		Derivation {
			ID: "Maintain.ContributionGraph",

			Version: "contribution-graph/1",

			Description: "VS Code contribution graph with profile/feature liveness and generated tables",

			Verb: "ContributionGraph",

			Section: Section::Artifacts,

			Artifact_Order: Some(9),

			Ledger: Ledger_Row {
				ID: "Maintain.ContributionGraph",

				Domain: "Maintain",

				Producer: "Maintain ContributionGraph",

				Source: "Element/Maintain/Configuration/Source/ContributionGraph/Derive.rs",

				Version: "contribution-graph/1",

				Schema: "Land.Certificate/1",

				Certificate: ".config/land/generated/contribution-graph/Certificate.json",

				Inputs: &[
					"Target/Knowledge.redb#Contract.Command",
					"Target/Knowledge.redb#Inventory.Menu",
					"Target/Knowledge.redb#Inventory.Keybinding",
					"Target/Knowledge.redb#Interface.ExtensionPoint",
					"Target/Knowledge.redb#Upstream.Contribution",
				],

				Outputs: &[
					"Element/Maintain/Configuration/Generated/ContributionGraph.rs",
					"Element/Maintain/Configuration/Generated/ContributionGraph.ts",
					"Element/Maintain/Configuration/Generated/ContributionGraphLiveness.ts",
					"Element/Rest/Configuration/Generated/ContributionLiveness.rs",
					".config/land/generated/contribution-graph/Certificate.json",
					"Target/Knowledge.redb#DerivedContributionGraphReport",
				],

				Regen: "cargo run -q -p Maintain -- ContributionGraph Emit",

				Policy: "Mixed",

				Certificate_Policy: "Canonical",

				Gate: "ContributionGraphCheck",

				Renderers: &[
					"Element/Maintain/Configuration/Source/ContributionGraph/Derive.rs",
					"Element/Maintain/Configuration/Source/ContributionGraph/Render.rs",
					"Element/Maintain/Configuration/Source/ContributionGraph/DCE/Render.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},
		Derivation {
			ID: "Maintain.Conformance",

			Version: "conformance/2",

			Description: "Canonical provenance certificate for the recorded Reactor conformance rows",

			Verb: "Derivations",

			Section: Section::Artifacts,

			Artifact_Order: Some(16),

			Ledger: Ledger_Row {
				ID: "Maintain.Conformance",

				Domain: "Maintain",

				Producer: "Maintain Conformance",

				Source: "Element/Maintain/Configuration/Source/Derivation/Conformance.rs",

				Version: "conformance/2",

				Schema: "Land.Certificate/1",

				Certificate: "Element/Mountain/Configuration/Source/IPC/ReactorConformance/Generated/Certificates.certificate.json",

				Inputs: &[
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/*.rs",
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/*/*.rs",
					"Substrate/Reactor/Source/Conformance.rs",
					"Substrate/Reactor/Source/Conformance/*.rs",
					"Target/Knowledge.redb#DerivedReactorConformanceCertificate",
				],

				Outputs: &[
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Generated/Certificates.certificate.json",
				],

				Regen: "cargo run -q -p Maintain -- Derivations Emit --Only Maintain.Conformance",

				Policy: "CheckedIn",

				Certificate_Policy: "Canonical",

				Gate: "ConformanceGate",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Derivation/Conformance.rs",
				],

				Mechanism: Mechanism::Report,

				Language: Language::Other,
			},
		},
		Derivation {
			ID: "Maintain.LanguageAssociations",

			Version: "language-associations/1",

			Description: "Derived VS Code language-association tables, aliases and built-in language ids",

			Verb: "LanguageAssociations",

			Section: Section::Artifacts,

			Artifact_Order: Some(17),

			Ledger: Ledger_Row {
				ID: "Maintain.LanguageAssociations",

				Domain: "Maintain",

				Producer: "Maintain LanguageAssociations",

				Source: "Element/Maintain/Configuration/Source/LanguageAssociations/Derive.rs",

				Version: "language-associations/1",

				Schema: "Land.Certificate/1",

				Certificate: "Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.certificate.json",

				Inputs: &[
					"Target/Knowledge.redb#Upstream.Contribution",
					"Element/Mountain/Configuration/LanguageAssociations.json",
				],

				Outputs: &[
					"Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.rs",
					"Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.certificate.json",
					"Element/Air/Configuration/Generated/ContributionLanguage.rs",
				],

				Regen: "cargo run -q -p Maintain -- LanguageAssociations",

				Policy: "CheckedIn",

				Certificate_Policy: "Canonical",

				Gate: "LanguageAssociationsGate",

				Renderers: &[
					"Element/Maintain/Configuration/Source/LanguageAssociations/Derive.rs",
					"Element/Maintain/Configuration/Source/LanguageAssociations/Render.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},
		Derivation {
			ID: "Maintain.AssetTables",

			Version: "asset-tables/2",

			Description: "Derived static asset MIME rows with cache/request policy flags and localized built-in theme tables",

			Verb: "AssetTables",

			Section: Section::Artifacts,

			Artifact_Order: Some(18),

			Ledger: Ledger_Row {
				ID: "Maintain.AssetTables",

				Domain: "Maintain",

				Producer: "Maintain AssetTables",

				Source: "Element/Maintain/Configuration/Source/AssetTables/Derive.rs",

				Version: "asset-tables/2",

				Schema: "Land.Certificate/1",

				Certificate: "Element/Mountain/Configuration/Generated/Asset/Tables.certificate.json",

				Inputs: &[
					"Substrate/Hosted/Source/MIME/FromExtension.rs",
					"Target/Knowledge.redb#Upstream.Contribution",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-abyss/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-defaults/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-kimbie-dark/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-modern-icons/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-monokai-dimmed/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-monokai/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-quietlight/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-red/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-seti/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-solarized-dark/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-solarized-light/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-tomorrow-night-blue/package.nls.json",
				],

				Outputs: &[
					"Element/Mountain/Configuration/Generated/Asset/Tables.rs",
					"Element/Sky/Source/Generated/Asset/Themes.ts",
					"Element/Mountain/Configuration/Generated/Asset/Tables.certificate.json",
				],

				Regen: "cargo run -q -p Maintain -- AssetTables",

				Policy: "CheckedIn",

				Certificate_Policy: "Canonical",

				Gate: "AssetTablesGate",

				Renderers: &[
					"Element/Maintain/Configuration/Source/AssetTables/Derive.rs",
					"Element/Maintain/Configuration/Source/AssetTables/Render.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},
		Derivation {
			ID: "Maintain.Codegen.DTO",

			Version: "dto/8",

			Description: "Common DTO Sky declarations and Mountain aliases derived from Rust DTO sources, plus the folded cross-language contract codecs (shared module, compact codec runtime module, one module per contract family and compatibility barrel) and DTO certificate",

			Verb: "Codegen",

			Section: Section::Generators,

			Artifact_Order: None,

			Ledger: Empty_Ledger,
		},
		Derivation {
			ID: "Maintain.Functionality",

			Version: "functionality/1",

			Description: "Canonical FunctionalityRegistry rows, typed Rust/TypeScript projections and Store::Derived publication",

			Verb: "Derivations",

			Section: Section::Generators,

			Artifact_Order: None,

			Ledger: Empty_Ledger,
		},
		Derivation {
			ID: "Maintain.GroveAPIBridge",

			Version: "grove-api-bridge/1",

			Description: "Grove built-in API method rows derived from upstream vscode.d.ts surface facts and typed APIBridge policy rows",

			Verb: "Derivations",

			Section: Section::Generators,

			Artifact_Order: None,

			Ledger: Empty_Ledger,
		},
		Derivation {
			ID: "Maintain.ReactorDescriptors",

			Version: "2",

			Description: "Derive and validate ReactorCommands/ReactorDomainCommands descriptor metadata from Common channel, Store vocabulary and authored row policy and prove the ReactorSchema routing projection consumes canonical SurfaceDescriptor rows",

			Verb: "Gate",

			Section: Section::Artifacts,

			Artifact_Order: Some(20),

			Ledger: Ledger_Row {
				ID: "Maintain.ReactorDescriptors",

				Domain: "Maintain",

				Producer: "Maintain ReactorDescriptors",

				Source: "Element/Maintain/Configuration/Source/Derivation/ReactorDescriptors.rs",

				Version: "2",

				Schema: "Land.Certificate/1",

				Certificate: "",

				Inputs: &[
					"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
					"Element/Common/Configuration/Source/Workbench/IPC/Channel/Priority/Priority.rs",
					"Substrate/Store/Source/Foundation/Vocabulary.rs",
					"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/FileRows.rs",
					"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/DomainRows.rs",
					"Element/Mountain/Configuration/Source/IPC/ReactorSchema/Canonical.rs",
					"Element/Mountain/Configuration/Source/IPC/ReactorSchema/Projection.rs",
					"Element/Mountain/Configuration/Source/IPC/ReactorSchema/VSCodeDts.rs",
					"Element/Mountain/Configuration/Source/IPC/ReactorSchema/VSCodeAPI.rs",
					"Element/Mountain/Configuration/Source/IPC/ReactorSchema/EffectClaim.rs",
					"Element/Mountain/Configuration/Source/IPC/ReactorSchema/Reverse.rs",
				],

				Outputs: &[],

				Regen: "cargo run -q -p Maintain -- Gate",

				Policy: "DirectiveOnly",

				Certificate_Policy: "DirectiveOnly",

				Gate: "ReactorDescriptorsCheck",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Derivation/ReactorDescriptors.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
		Derivation {
			ID: "Maintain.CommandWire",

			Version: "command-wire/1",

			Description: "Typed Rust command-wire enums, row tables and wire() dispatch derived from Reactor descriptor rows and typed command enum declarations",

			Verb: "CommandWire",

			Section: Section::Artifacts,

			Artifact_Order: Some(19),

			Ledger: Ledger_Row {
				ID: "Maintain.CommandWire",

				Domain: "Maintain",

				Producer: "Maintain CommandWire",

				Source: "Element/Maintain/Configuration/Source/CommandWire/Derive.rs",

				Version: "command-wire/1",

				Schema: "Land.Certificate/1",

				Certificate: "Element/Mountain/Configuration/Generated/IPC/CommandWire.certificate.json",

				Inputs: &[
					"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
					"Element/Common/Configuration/Source/Workbench/IPC/Channel/Priority/Priority.rs",
					"Element/Mountain/Configuration/Source/IPC/CommandRuntime/Command/File.rs",
					"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/FileRows.rs",
					"Element/Mountain/Configuration/Source/IPC/CommandRuntime/Command/Domain.rs",
					"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/DomainRows.rs",
					"Substrate/Store/Source/Foundation/Vocabulary.rs",
				],

				Outputs: &[
					"Element/Mountain/Configuration/Generated/IPC/CommandWire.rs",
					"Element/Mountain/Configuration/Generated/IPC/CommandWire.certificate.json",
				],

				Regen: "cargo run -q -p Maintain -- CommandWire",

				Policy: "CheckedIn",

				Certificate_Policy: "Canonical",

				Gate: "CommandWireCheck",

				Renderers: &[
					"Element/Maintain/Configuration/Source/CommandWire/Derive.rs",
					"Element/Maintain/Configuration/Source/CommandWire/Render.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},
		Derivation {
			ID: "Maintain.TestBuildContract",

			Version: "test-build-contract/1",

			Description: "Static upstream test-build contract (harness assets, test pins, applicability overlay, defaults) and its build-only provenance certificate",

			Verb: "Derivations",

			Section: Section::Artifacts,

			Artifact_Order: Some(21),

			Ledger: Ledger_Row {
				ID: "Maintain.TestBuildContract",

				Domain: "Maintain",

				Producer: "Maintain TestBuildContract",

				Source: "Element/Maintain/Configuration/Source/Derivation/TestBuild.rs",

				Version: "test-build-contract/1",

				Schema: "Land.Certificate/1",

				Certificate: "",

				Inputs: &[
					"Element/Rest/Configuration/Source/Test/Stage/Harness.rs",
					"Element/Rest/Configuration/Source/Test/Gate/Roots.rs",
					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Environment/Test_Build.rs",
					"package.json",
					"Element/Rest/Test/Upstream/Applicability/land.json",
					"Element/Sky/Source/Workbench/TestHarness",
					"Element/Rest/Test/Upstream/Run.mjs",
					"Element/Rest/Test/Upstream/Build.ps1",
					"Element/Rest/Test/Upstream/ElectronOracle.mjs",
					"Element/Mountain/Test/Run.ps1",
					"Element/Mountain/Test/App/TauriIPCTransport.test.mjs",
					"Element/Rest/Configuration/Test/Program.json",
					"Element/Rest/Configuration/Source/Test/Build/Program.rs",
					"Element/Mountain/Configuration/Test/Program.json",
					"Element/Cocoon/Configuration/Test/Program.json",
				],

				Outputs: &[
					"Target/land-test/TestBuildContract.certificate.json",
				],

				Regen: "cargo run -q -p Maintain -- Derivations Emit --Only Maintain.TestBuildContract",

				Policy: "BuildOnly",

				Certificate_Policy: "GateOnly",

				Gate: "TestBuildContractCheck",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Derivation/TestBuild.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
		Derivation {
			ID: "Maintain.DecisionPolicy",

			Version: "decision-policy/3",

			Description: "Generated decision policy: operation-class timeout/retry decisions with provenance",

			Verb: "DecisionPolicy",

			Section: Section::Artifacts,

			Artifact_Order: Some(22),

			Ledger: Ledger_Row {
				ID: "Maintain.DecisionPolicy",

				Domain: "Maintain",

				Producer: "Maintain DecisionPolicy",

				Source: "Element/Maintain/DecisionPolicy/Source/Derive.rs",

				Version: "decision-policy/3",

				Schema: "Land.DecisionPolicy/1",

				Certificate: "",

				Inputs: &[
					"Element/Maintain/DecisionPolicy/Source",
					"Substrate/Hosted/Source/Backoff/Policy.rs",
				],

				Outputs: &[
					"Element/Common/TypeScript/Generated/DecisionPolicy/DecisionPolicy.ts",
					"Element/Mountain/Configuration/Generated/DecisionPolicy/DecisionPolicy.rs",
					"Target/Knowledge.redb#DerivedDecisionPolicy",
				],

				Regen: "cargo run -q -p Maintain -- DecisionPolicy",

				Policy: "Mixed",

				Certificate_Policy: "GateOnly",

				Gate: "DecisionPolicyCheck",

				Renderers: &[
					"Element/Maintain/DecisionPolicy/Source/Derive.rs",
					"Element/Maintain/DecisionPolicy/Source/Render.rs",
				],

				Mechanism: Mechanism::Quote,

				Language: Language::Rust,
			},
		},
		Derivation {
			ID: "Maintain.StateAuthority",

			Version: "state-authority/1",

			Description: "Generated single-authority state matrix: per-domain owner, upstream service fact, Sky projection/gate and mirror verdict",

			Verb: "StateAuthority",

			Section: Section::Artifacts,

			Artifact_Order: Some(23),

			Ledger: Ledger_Row {
				ID: "Maintain.StateAuthority",

				Domain: "Maintain",

				Producer: "Maintain StateAuthority",

				Source: "Element/Maintain/StateAuthority/Source/Library.rs",

				Version: "state-authority/1",

				Schema: "Land.StateAuthority/1",

				Certificate: "",

				Inputs: &[
					"Element/Maintain/CodegenServices/Source/Services/Record/Manifest.rs",
					"Element/Maintain/CodegenServices/Source/Services/Record/Manifest",
					"Target/Knowledge.redb#DerivedMainThreadProtocol",
					"Element/Sky/Source/Function/Sky/Bridge",
					"Element/Sky/Source/Function/Sky/Bridge/Function/InstallSkyBridge.ts",
					"Element/Wind/Source/IPC/SkyEvent.ts",
					"Element/Maintain/Configuration/Codegen/SkyBridgeAdaptersPolicy.json",
				],

				Outputs: &[
					"Element/Common/TypeScript/Generated/StateAuthority/StateAuthority.ts",
					"Target/Knowledge.redb#DerivedStateAuthority",
				],

				Regen: "cargo run -q -p Maintain -- StateAuthority",

				Policy: "Mixed",

				Certificate_Policy: "GateOnly",

				Gate: "StateAuthorityCheck",

				Renderers: &[
					"Element/Maintain/StateAuthority/Source/Library.rs",
				],

				Mechanism: Mechanism::Syntactic,

				Language: Language::TypeScript,
			},
		},
		Derivation {
			ID: "Maintain.Ownership",

			Version: "ownership/1",

			Description: "Generated artifact ownership map: producer, owned outputs, declared consumers and drift findings",

			Verb: "Ownership",

			Section: Section::Artifacts,

			Artifact_Order: Some(24),

			Ledger: Ledger_Row {
				ID: "Maintain.Ownership",

				Domain: "Maintain",

				Producer: "Maintain Ownership",

				Source: "Element/Maintain/Configuration/Source/Ownership.rs",

				Version: "ownership/1",

				Schema: "Land.Ownership/1",

				Certificate: "",

				Inputs: &[
					"Element/Maintain/Configuration/Source/Registry.rs",
					"Element/Maintain/Configuration/Source/Registry",
					"Element/Maintain/Configuration/Source/Validate/Check/JSON_Boundary.rs",
					"Element/Maintain/Configuration/Source/Ownership.rs",
					"Element/*/Configuration/Generated",
					"Element/*/Source/Generated",
					".config/land/generated",
				],

				Outputs: &[".config/land/generated/ownership/Ownership.toml"],

				Regen: "cargo run -q -p Maintain -- Ownership",

				Policy: "CheckedIn",

				Certificate_Policy: "GateOnly",

				Gate: "ownership",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Ownership.rs",
					"Element/Maintain/Configuration/Source/Ownership/Render.rs",
					"Element/Maintain/Configuration/Source/Ownership/Size/Render.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
		Derivation {
			ID: "Maintain.WorkspaceTopology",

			Version: "workspace-topology/1",

			Description: "Typed workspace topology audit and owned manifest projection: npm packages, internal exports/dependencies, tsconfig paths, source aliases, Cargo members/dependencies and crate edges",

			Verb: "WorkspaceTopology",

			Section: Section::Artifacts,

			Artifact_Order: Some(25),

			Ledger: Ledger_Row {
				ID: "Maintain.WorkspaceTopology",

				Domain: "Maintain",

				Producer: "Maintain WorkspaceTopology",

				Source: "Element/Maintain/WorkspaceTopology/Source/Library.rs",

				Version: "workspace-topology/1",

				Schema: "Land.WorkspaceTopology/1",

				Certificate: "",

				Inputs: &[
					"Element/Maintain/WorkspaceTopology/Source",
					"package.json",
					"Element/Common/package.json",
					"Element/Wind/package.json",
					"Element/Sky/package.json",
					"Element/Cocoon/package.json",
					"Element/Rest/package.json",
					"Element/Worker/package.json",
					"Element/Echo/package.json",
					"Element/Common/tsconfig.base.json",
					"Element/Common/tsconfig.json",
					"Element/Sky/tsconfig.json",
					"Element/Wind/tsconfig.json",
					"Element/Cocoon/tsconfig.json",
					"Element/Echo/tsconfig.base.json",
					"Element/Worker/tsconfig.base.json",
					"Element/Cocoon/vitest.config.ts",
					"Element/Sky/vitest.config.ts",
					"Element/Wind/vitest.config.ts",
					"Element/Sky/astro.config.ts",
					"Cargo.toml",
					"Element/*/Cargo.toml",
					"Substrate/*/Cargo.toml",
				],

				Outputs: &[],

				Regen: "cargo run -q -p Maintain -- WorkspaceTopology",

				Policy: "DirectiveOnly",

				Certificate_Policy: "DirectiveOnly",

				Gate: "WorkspaceTopologyCheck",

				Renderers: &[
					"Element/Maintain/WorkspaceTopology/Source/Library.rs",
					"Element/Maintain/WorkspaceTopology/Source/Render.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
		Derivation {
			ID: "Maintain.SelfSolution",

			Version: "self-solution/1",

			Description: "Canonical self-solution fixed-point/parity/conformance certificate over the Carrier Ontology SelfSolution register",

			Verb: "Derivations",

			Section: Section::Artifacts,

			Artifact_Order: Some(26),

			Ledger: Ledger_Row {
				ID: "Maintain.SelfSolution",

				Domain: "Maintain",

				Producer: "Maintain SelfSolution",

				Source: "Element/Maintain/Configuration/Source/Derivation/SelfSolution.rs",

				Version: "self-solution/1",

				Schema: "Land.Certificate/1",

				Certificate: "",

				Inputs: &[
					"Substrate/Carrier/Source/Ontology/SelfSolution.rs",
					"Substrate/Carrier/Source/Ontology/SelfSolution/*.rs",
					"Substrate/Carrier/Source/Ontology.rs",
					"Substrate/Carrier/Source/ConnectorModel.rs",
					"Element/Common/TypeScript/Interface/Ontology/SelfSolution.ts",
					"Element/Maintain/Configuration/Source/Validate/Check/Self_Solution.rs",
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Self_Solution_Check.rs",
				],

				Outputs: &["Target/SelfSolution/SelfSolution.certificate.json"],

				Regen: "cargo run -q -p Maintain -- Derivations Emit --Only Maintain.SelfSolution",

				Policy: "BuildOnly",

				Certificate_Policy: "GateOnly",

				Gate: "SelfSolutionCheck",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Derivation/SelfSolution.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
		Derivation {
			ID: "Maintain.SourceInventory",

			Version: "source-inventory/1",

			Description: "Canonical first-party source inventory: files, inline/out-of-line/macro modules, type declarations, tests and digests published as DerivedSourceInventory",

			Verb: "SourceInventory",

			Section: Section::Artifacts,

			Artifact_Order: Some(27),

			Ledger: Ledger_Row {
				ID: "Maintain.SourceInventory",

				Domain: "Maintain",

				Producer: "Maintain SourceInventory",

				Source: "Element/Maintain/Configuration/Source/Derivation/SourceInventory.rs",

				Version: "source-inventory/1",

				Schema: "Land.SourceInventory/1",

				Certificate: "",

				Inputs: &[
					"Element/Maintain/Configuration/Source/Derivation/SourceInventory.rs",
					"Element/Maintain/Configuration/Source/Derivation/SourceInventory",
					"Element/**/Source",
					"Element/**/Test",
					"Substrate/**/Source",
					"Substrate/**/Test",
					"TelemetryStack",
					"Element/*/Cargo.toml",
					"Element/*/*/Cargo.toml",
					"Substrate/*/Cargo.toml",
				],

				Outputs: &["Target/Knowledge.redb#DerivedSourceInventory"],

				Regen: "cargo run -q -p Maintain -- SourceInventory",

				Policy: "BuildOnly",

				Certificate_Policy: "GateOnly",

				Gate: "derivations",

				Renderers: &[
					"Element/Maintain/Configuration/Source/Derivation/SourceInventory.rs",
					"Element/Maintain/Configuration/Source/Derivation/SourceInventory/Scan.rs",
					"Element/Maintain/Configuration/Source/Derivation/SourceInventory/Rust.rs",
					"Element/Maintain/Configuration/Source/Derivation/SourceInventory/Rust/Macros.rs",
					"Element/Maintain/Configuration/Source/Derivation/SourceInventory/TypeScript.rs",
					"Element/Maintain/Configuration/Source/Derivation/SourceInventory/Crates.rs",
					"Element/Maintain/Configuration/Source/Derivation/SourceInventory/Paths.rs",
					"Element/Maintain/Configuration/Source/Derivation/SourceInventory/Finalize.rs",
					"Element/Maintain/Configuration/Source/Derivation/SourceInventory/Test.rs",
				],

				Mechanism: Mechanism::Config,

				Language: Language::Other,
			},
		},
	];

	static RESOLVED: std::sync::OnceLock<Vec<Derivation>> =
		std::sync::OnceLock::new();

	RESOLVED
		.get_or_init(|| {
			AUTHORED
				.iter()
				.map(|Row| {
					let mut Row = *Row;

					if Row.Section == Section::Generators {
						Row.Ledger = Generator_Ledger(Row.ID);
					}

					Row
				})
				.collect()
		})
		.as_slice()
}

use crate::Derivation::Struct as Derivation;
use crate::Derivation::Generator_Ledger::Fn as Generator_Ledger;
use crate::Generator::Language::Enum as Language;
use crate::Ledger::Ledger_Row::Empty::Const as Empty_Ledger;
use crate::Ledger::Ledger_Row::Struct as Ledger_Row;
use crate::Generator::Mechanism::Enum as Mechanism;
use crate::Ledger::Section::Enum as Section;
