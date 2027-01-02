//! # Registry::Validators: every Validate::Registry::All checker in execution order
//!
//! ## Contract
//!
//! - `Fn()`: the validator rows in execution order projected by
//!   `Validate::Registry::All`; each row owns name, description, kind, source,
//!   test anchors, negative controls, input declarations and runner pointer.
//! - `inputs!`: collects validator input declarations into a `'static` slice
//!   without temporary lifetimes.
//!
//! ## Limits
//!
//! - Rows only; `Validate::Run_Gated` runs the pointers.

/// Collect validator inputs into a `'static` slice without temporary lifetimes.
macro_rules! inputs {

	($($Path:literal),* $(,)?) => {
		{
			const Declared:&'static [Input_Declaration] = &[$(Declare_File($Path)),*];

			Declared
		}
	};

	($($Entry:expr),* $(,)?) => {
		{
			const Declared:&'static [Input_Declaration] = &[$($Entry),*];

			Declared
		}
	};
}

/// Every `Validate::Registry::All` checker in execution order.
pub fn Fn() -> &'static [Validator::Struct] {
	static ROWS: std::sync::OnceLock<Vec<Validator::Struct>> =
		std::sync::OnceLock::new();

	ROWS
		.get_or_init(|| {
			vec![
		Validator::Struct {
			Name:"defines",

			Description:"Runtime build-define tables agree with their authored owners",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/FeatureMatrix.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Test/FeatureMatrix.rs", "cargo_features_of_maps_declared_tiers_and_flags")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/FeatureMatrix.rs#feature_matrix_validate_rejects_tampered_capability_and_missing_feature")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Defines.rs",
				),

				Declare_File(
					"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",
				),

				Declare_File("Element/Wind/Source/Configuration/Defines.ts"),

				Declare_File("Element/Wind/Source/Configuration/Route/Resolve"),

				Declare_File("Element/Sky/astro.config.ts"),
			),

			Run:crate::Validate::Check::Defines::Run,
		},
		Validator::Struct {
			Name:"tauri-config",

			Description:"Tauri configuration invariants",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Tools/TauriSurface/Tests.rs", "CapabilityPermissionsRejectUnknownAndRedundantGrants")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Tools/TauriSurface/Tests.rs#CapabilityPermissionsRejectUnknownAndRedundantGrants")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Tauri_Config.rs",
				),

				Declare_File("Element/Mountain/tauri.conf.json"),

				Declare_File("Element/Mountain/tauri.conf.prod.json"),

				Declare_File("Element/Mountain/tauri.microsoftstore.conf.json"),

				Declare_File("Element/Mountain/Cargo.toml"),

				Declare_File(
					"Element/Mountain/Configuration/TauriSecurity.json",
				),
			),

			Run:crate::Validate::Check::Tauri_Config::Run,
		},
		Validator::Struct {
			Name:"dto-contracts",

			Description:"DTO wire-name, alias, optionality and certificate contract checks",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/DTO_Contracts.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/CodegenContract/Source/Contract/Tests/Render/Are_Deterministic_And_Provenanced.rs", "Renderers_Are_Deterministic_And_Provenanced")] },

			Vitest_Tests:const { &[Anchor::Test::Fn("Element/Common/tests/CrossLanguage.test.ts", "decodes canonical and legacy Output payloads and encodes canonical wire JSON")] },

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Contract/dto_contracts_accepts_minimal_manifest_and_flags_structural_violations.rs#dto_contracts_accepts_minimal_manifest_and_flags_structural_violations")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/DTO_Contracts.rs",
				),

				Declare_File("Element/Sky/Source/Generated/DTO"),

				Declare_File("Element/Common/TypeScript/Generated/Contract"),

				Declare_File(
					"Element/Common/Configuration/Source/Generated/Contract",
				),

				Declare_File("Element/Maintain/DeriveDTO/Source/DTO"),

				Declare_File("Element/Maintain/CodegenDTO/Source/Generator/DTO"),

				Declare_File(
					"Element/Maintain/CodegenDTO/Source/Derivation/DTO.rs",
				),

				Declare_File("Element/Maintain/CodegenContract/Source/Contract"),

				Declare_File("Element/Common/Configuration/Source/Contract"),

				Declare_File("Element/Mountain/Configuration/Source"),
			),

			Run:crate::Validate::Check::DTO_Contracts::Run,
		},
		Validator::Struct {
			Name:"runtime-ts",

			Description:"Generated runtime TypeScript parses and matches its owners",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Runtime_Ts.rs",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Extractor/Runtime/runtime_rust_hits_ignore_value_bindings_named_like_parser_crates.rs#runtime_rust_hits_ignore_value_bindings_named_like_parser_crates")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Runtime_Ts.rs",
				),

				Declare_File("Cargo.toml"),

				Declare_File("Element/Mountain/Cargo.toml"),

				Declare_File("Element/Sky/package.json"),

				Declare_File("Element/Wind/package.json"),

				Declare_File("Element/Worker/package.json"),

				Declare_File("Element/Cocoon/package.json"),

				Declare_File("Element/Rest/package.json"),

				Declare_File("Element/Sky/Source"),

				Declare_File("Element/Wind/Source"),

				Declare_File("Element/Worker/Source"),

				Declare_File("Element/Cocoon/Source"),

				Declare_File("Element/Mountain/Configuration/Source"),
			),

			Run:crate::Validate::Check::Runtime_Ts::Run,
		},
		Validator::Struct {
			Name:"fact-keys",

			Description:"Derived fact key tables agree with protocol facts and Route.rs",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Facts.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Facts.rs", "Contribution_Registry_Accepts_Fresh_Artifacts_And_Refuses_Stale")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Validate/Check/Facts.rs#Contribution_Registry_Accepts_Fresh_Artifacts_And_Refuses_Stale")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Fact_Derived_Keys.rs",
				),

				Declare_File(
					"Element/Mountain/Configuration/Generated/Fact/Keys.rs",
				),

				Declare_File(
					"Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json",
				),

				Declare_File(
					"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguageFeatures/Routing/Channels.rs",
				),

				Declare_Digest("Target/Knowledge.redb#Upstream.VSCodeProtocol"),

				Declare_Digest("Target/Knowledge.redb#Contract.Channel"),
			),

			Run:crate::Validate::Check::Fact_Derived_Keys::Run,
		},
		Validator::Struct {
			Name:"facts",

			Description:"Rest fact snapshot exists and is fresh",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Facts.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Facts.rs", "Contribution_Registry_Accepts_Fresh_Artifacts_And_Refuses_Stale")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Validate/Check/Facts.rs#Contribution_Registry_Accepts_Fresh_Artifacts_And_Refuses_Stale")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Facts.rs",
				),

				Declare_File(
					"Element/Mountain/Configuration/Generated/ContributionRegistry.rs",
				),

				Declare_File(
					"Element/Mountain/Configuration/Generated/ConfigurationModel.rs",
				),

				Declare_File(
					"Element/Mountain/Configuration/Generated/Rest/Commands.rs",
				),

				Declare_File("Element/Sky/Source/Generated"),

				Declare_File(
					"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact",
				),

				Declare_Digest("Target/Knowledge.redb#Upstream.FactSnapshot"),

				Declare_Digest("Target/Knowledge.redb#Upstream.FactScan"),

				Declare_File("Element/Rest/Configuration/Source/Fact"),
			),

			Run:crate::Validate::Check::Facts::Run,
		},
		Validator::Struct {
			Name:"knowledge-dce",

			Description:"Knowledge DCE plan, certificate, state and route dispatch parity",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Knowledge_DCE_Parity.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Test/KnowledgeDCE.rs", "overlays_parse_nested_tiers_and_product_flavor")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/KnowledgeDCE.rs#stage_keys_change_when_a_decision_changes")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Knowledge_DCE_Parity.rs",
				),

				Declare_File(
					"Element/Wind/Source/Service/TauriMainProcessService/Tier/Generated/RouteDispatch.ts",
				),

				Declare_File(
					"Element/Maintain/Configuration/Source/KnowledgeDCE",
				),

				Declare_File("Element/Maintain/Generator/Source/KnowledgeDCE"),

				Declare_Digest("Target/Knowledge.redb#DerivedKnowledgeDCEPlan"),

				Declare_Digest(
					"Target/Knowledge.redb#DerivedKnowledgeDCEState",
				),
			),

			Run:crate::Validate::Check::Knowledge_DCE_Parity::Run,
		},
		Validator::Struct {
			Name:"shared-framework",

			Description:"Shared-framework hard rules and ratchet baselines",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Shared_Framework.rs",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Naming/Fcd/fcd_scan_flags_authored_legacy_paths_and_ignores_generated_or_validator_owned_ones.rs#fcd_scan_flags_authored_legacy_paths_and_ignores_generated_or_validator_owned_ones")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Shared_Framework.rs",
				),

				Declare_File(
					"Element/Maintain/Configuration/Validate/Baseline/shared-framework.json",
				),

				Declare_File("Element"),

				Declare_File("Substrate"),

				Declare_File("Documentation"),

				Declare_File("Cargo.toml"),

				Declare_File("package.json"),
			),

			Run:crate::Validate::Check::Shared_Framework::Run,
		},
		Validator::Struct {
			Name:"bundle-dce",

			Description:"Bundle DCE decisions agree with their owners",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/FeatureMatrix.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Test/FeatureMatrix.rs", "cargo_features_of_maps_declared_tiers_and_flags")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/FeatureMatrix.rs#feature_matrix_validate_rejects_tampered_capability_and_missing_feature")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Bundle_DCE.rs",
				),

				Declare_File("Element/Sky/Target/Static"),

				Declare_File("Element/Rest/Target/Static"),
			),

			Run:crate::Validate::Check::Bundle_DCE::Run,
		},
		Validator::Struct {
			Name:"derivations",

			Description:"Derivation catalog metadata, certificates and profile/feature matrix",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Derivations.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Test/Derivation/Registration.rs", "RegistryDrivesValidatorsGatesAndCLIVerbs")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Ownership/derivations_flags_missing_ledger_and_fact_problems.rs#derivations_flags_missing_ledger_and_fact_problems")] },

			Inputs:Derivation::Inputs::Fn(),

			Run:crate::Validate::Check::Derivations::Run,
		},
		Validator::Struct {
			Name:"provenance",

			Description:"Generated-artifact provenance manifest digests are fresh and declared generated outputs (including directories, JSON certificates, TOML metadata, protocol and npm configuration outputs) carry no stale source/module paths, retired crate/module markers or template markers",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Ownership_Invariant,

			Source:"Element/Maintain/Configuration/Source/Ownership/Render.rs",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Ownership/Tests.rs#Check_Refuses_Artifact_Without_Producer")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Provenance.rs",
				),

				Declare_File(
					"Element/Maintain/Configuration/Source/Provenance",
				),

				Declare_File("Element/Maintain/Generator/Source/Provenance"),

				Declare_File(
					"Element/Maintain/Configuration/Source/Registry.rs",
				),

				Declare_File("Element/Maintain/GeneratorRegistry/Source"),

				Declare_File("Element/Maintain/Configuration/Source/Registry"),

				Declare_Owner("Maintain"),

				Declare_Owner("Exchange"),

				Declare_Owner("Common"),

				Declare_Digest("Target/Knowledge.redb#DerivedProvenanceLedger"),
			),

			Run:crate::Validate::Check::Provenance::Run,
		},
		Validator::Struct {
			Name:"tauri-surface",

			Description:"Tauri command/ACL/CSP/MIME surface and per-profile capabilities",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Tools/TauriSurface/Tests.rs", "CapabilityPermissionsRejectUnknownAndRedundantGrants")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Tools/TauriSurface/Tests.rs#CapabilityPermissionsRejectUnknownAndRedundantGrants")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Tools/TauriSurface",
				),

				Declare_File(
					"Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",
				),

				Declare_File("Element/Mountain/tauri.conf.json"),

				Declare_File("Element/Mountain/permissions"),

				Declare_File("Element/Mountain/capabilities"),

				Declare_File(
					"Element/Mountain/Configuration/TauriSecurity.json",
				),

				Declare_File("Element/Mountain/Cargo.toml"),

				Declare_File("Element/Mountain/Configuration/Generated/Tauri"),

				Declare_File(".config/land/profiles.toml"),

				Declare_File(
					"Element/Maintain/CodegenTier/Source/Output/Tier/CargoFeatures.rs",
				),

				Declare_File(
					"Element/Maintain/CodegenTier/Source/Output/Tier/Table/Capabilities.rs",
				),

				Declare_File("Substrate/Hosted/Source/MIME/FromExtension.rs"),

				Declare_Digest("Target/Knowledge.redb#Upstream.TauriConfig"),
			),

			Run:crate::Validate::Registry::Tool_Tauri_Surface,
		},
		Validator::Struct {
			Name:"tauri-scripts",

			Description:"Embedded Tauri runtime scripts parse and carry no unresolved placeholders",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Tools/TauriSurface/Tests.rs", "CapabilityPermissionsRejectUnknownAndRedundantGrants")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Tools/TauriSurface/Tests.rs#CapabilityPermissionsRejectUnknownAndRedundantGrants")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/ToolsCore/Source/TauriScripts.rs",
				),

				Declare_File("Dependency/Tauri/Dependency/Tauri"),
			),

			Run:crate::Validate::Registry::Tool_Tauri_Scripts,
		},
		Validator::Struct {
			Name:"tauri-global-api",

			Description:"Tauri global API stays lazy",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Tools/TauriSurface/Tests.rs", "CapabilityPermissionsRejectUnknownAndRedundantGrants")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Tools/TauriSurface/Tests.rs#CapabilityPermissionsRejectUnknownAndRedundantGrants")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/ToolsCore/Source/TauriGlobalAPI.rs",
				),

				Declare_File("Element/Sky/Source"),

				Declare_File("Element/Wind/Source"),

				Declare_File("Element/Rest/Configuration/Source"),

				Declare_File("Element/Cocoon/Source"),

				Declare_File("Element/Common/Source"),

				Declare_File("Element/Worker/Source"),

				Declare_File("Element/Mountain/Configuration/Source"),

				Declare_File("Element/Maintain/Configuration/Source"),

				Declare_File(
					"Substrate/Store/Source/Interface/Host/Declaration/Template/Defaults_Decl.rs",
				),

				Declare_File(
					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/TauriConfigOverride.rs",
				),

				Declare_File(
					"Element/Mountain/Configuration/Source/Binary/Build/Builder/WindowBuild/TauriDiag.ts",
				),

				Declare_File("Dependency/Tauri/Dependency/Tauri"),
			),

			Run:crate::Validate::Registry::Tool_Tauri_Global_API,
		},
		Validator::Struct {
			Name:"tauri-patch-boundary",

			Description:"Vendored Tauri/Tao/Wry patch registry and helper wiring",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Tools/TauriSurface/Tests.rs", "CapabilityPermissionsRejectUnknownAndRedundantGrants")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Tools/TauriSurface/Tests.rs#CapabilityPermissionsRejectUnknownAndRedundantGrants")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Tools/TauriPatchBoundary.rs",
				),

				Declare_File("Dependency/Tauri/Dependency/Tauri/crates"),

				Declare_File("Dependency/Tauri/Dependency/Wry/src"),

				Declare_File(
					"Dependency/Tauri/Dependency/PluginsWorkspace/plugins",
				),

				Declare_File("Element/Mountain"),
			),

			Run:crate::Validate::Registry::Tool_Tauri_Patch_Boundary,
		},
		Validator::Struct {
			Name:"build-config",

			Description:"Cargo/Tauri build configuration invariants",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/ToolsCore/Source/BuildConfig.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/ToolsCore/Source/BuildConfig/Tests.rs", "RepositoryBuildConfigPasses")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/ToolsCore/Source/BuildConfig/Tests.rs#ConfigProfileJobsAndLtoAreReported")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/ToolsCore/Source/BuildConfig.rs",
				),

				Declare_File(".cargo/config.toml"),

				Declare_File("Cargo.toml"),

				Declare_File("Element/Mountain/Cargo.toml"),

				Declare_File("Element/Mountain/tauri.conf.json"),

				Declare_File(
					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/TauriConfigOverride.rs",
				),

				Declare_File(
					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/Execute.rs",
				),
			),

			Run:crate::Validate::Registry::Tool_Build_Configuration,
		},
		Validator::Struct {
			Name:"nls",

			Description:"NLS localization artifacts and typed projections are current",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/ToolsCore/Source/NLS.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/ToolsCore/Source/NLS/Tests.rs", "ConsistentArtefactsPassEveryCheck")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/ToolsCore/Source/NLS/Tests.rs#MetadataMismatchAndMissingSlotAreReported")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/ToolsCore/Source/NLS.rs",
				),

				Declare_File("Element/Maintain/ToolsCore/Source/NLS"),

				Declare_File("Element/Rest/Target/Bundle"),

				Declare_File(
					"Dependency/Microsoft/Dependency/Editor/build/lib/i18n.ts",
				),

				Declare_File(
					"Dependency/Microsoft/Dependency/Editor/extensions/*/package.nls*.json",
				),

				Declare_File(
					"Element/Common/Configuration/Source/Workbench/Localization/LocaleLabels.rs",
				),

				Declare_File(
					"Element/Common/Configuration/Source/Generated/NLS",
				),

				Declare_File("Element/Sky/Source/Generated/NLS"),
			),

			Run:crate::Validate::Registry::Tool_NLS,
		},
		Validator::Struct {
			Name:"coverage-matrix",

			Description:"Derived coverage summary tables and the derived section 6 gap register",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/ToolsCore/Source/CoverageMatrix.rs",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:&[],

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/ToolsCore/Source/CoverageMatrix.rs",
				),

				Declare_File(
					"Element/Maintain/ToolsCore/Source/CoverageMatrix",
				),

				Declare_File(
					"Documentation/GitHub/VSCode-API-Coverage-Matrix.md",
				),

				Declare_Digest("Target/Knowledge.redb#Upstream.VSCodeAPI"),

				Declare_Digest("Target/Knowledge.redb#DerivedSurface"),

				Declare_Digest("Target/Knowledge.redb#DerivedProtocol"),

				Declare_Digest(
					"Target/Knowledge.redb#DerivedReactorConformanceCertificate",
				),
			),

			Run:crate::Validate::Registry::Tool_Coverage_Matrix,
		},
		Validator::Struct {
			Name:"service-graph",

			Description:"Static workbench DI, service bag and Tauri state graph",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Ownership_Invariant,

			Source:"Element/Maintain/ServiceGraph/Source/Check.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Test/ServiceGraph.rs", "Disabled_Impact_Reports_Service_Left_Without_Registrant")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/ServiceGraph.rs#Disabled_Impact_Reports_Service_Left_Without_Registrant")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/ServiceGraph/Source",
				),

				Declare_File(
					"Element/Sky/Source/Function/Sky/Bridge/Services.d.ts",
				),

				Declare_File("Element/Sky/Source"),

				Declare_File("Element/Wind/Source"),

				Declare_File("Element/Mountain/Configuration/Source"),

				Declare_File(
					"Element/Rest/Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts",
				),

				Declare_Digest("Target/Knowledge.redb#Contract.Service"),

				Declare_Digest("Target/Knowledge.redb#Contract.Schema"),
			),

			Run:crate::Validate::Registry::Service_Graph,
		},
		Validator::Struct {
			Name:"oxc-facade",

			Description:"OXC parser facade boundaries",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Oxc_Facade.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Test/OxcFacade.rs", "scan_text_counts_direct_imports_ast_visit_and_qualified_paths")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/OxcFacade.rs#scan_text_counts_direct_imports_ast_visit_and_qualified_paths")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Oxc_Facade.rs",
				),

				Declare_File(
					"Element/Maintain/Configuration/Validate/Baseline/oxc-facade.json",
				),

				Declare_File("Element"),

				Declare_File("Substrate"),
			),

			Run:crate::Validate::Check::Oxc_Facade::Run,
		},
		Validator::Struct {
			Name:"acronym-naming",

			Description:"Canonical acronym casing, full words and present-tense action names in first-party source and generator output",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Acronym_Naming.rs",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Naming/Acronym/acronym_naming_ratchet_reports_only_words_absent_from_the_baseline.rs#acronym_naming_ratchet_reports_only_words_absent_from_the_baseline")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Acronym_Naming.rs",
				),

				Declare_File(
					"Element/Maintain/Configuration/Validate/Baseline/acronym-naming.json",
				),

				Declare_File("Element"),

				Declare_File("Substrate"),

				Declare_File("TelemetryStack"),

				Declare_File("Script"),

				Declare_File("Require"),

				Declare_File("Documentation"),
			),

			Run:crate::Validate::Check::Acronym_Naming::Run,
		},
		Validator::Struct {
			Name:"dependency-graph",

			Description:"Dependency graph policy and layering",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Ownership_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Dependency_Graph.rs",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Dependency/dependency_graph_reports_unused_test_only_feature_workspace_and_legacy_debt.rs#dependency_graph_reports_unused_test_only_feature_workspace_and_legacy_debt")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Dependency_Graph.rs",
				),

				Declare_File(
					"Element/Maintain/Configuration/Validate/Baseline/dependency-graph.json",
				),

				Declare_File("Cargo.toml"),

				Declare_File("Element"),

				Declare_File("Substrate"),
			),

			Run:crate::Validate::Check::Dependency_Graph::Run,
		},
		Validator::Struct {
			Name:"dependency-pins",

			Description:"Typed upstream/dependency pin manifest agrees with Cargo, package, pnpm, product and gitlink pins",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Dependency_Pins.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Dependency/Source/Manifest.rs", "a_duplicate_crate_pin_is_refused")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Dependency/Source/Manifest.rs#a_duplicate_crate_pin_is_refused")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Dependency_Pins.rs",
				),

				Declare_File("Cargo.toml"),

				Declare_File("package.json"),

				Declare_File(".nvmrc"),

				Declare_File("Element/Rest/package.json"),

				Declare_File("pnpm-workspace.yaml"),

				Declare_File("pnpm-lock.yaml"),

				Declare_File(".gitmodules"),

				Declare_File(
					"Dependency/Microsoft/Dependency/Editor/product.json",
				),

				Declare_File(
					"Dependency/Microsoft/Dependency/Editor/package.json",
				),

				Declare_File("Dependency/Microsoft/Dependency/Editor/.nvmrc"),

				Declare_File(
					"Element/Maintain/Dependency/Source",
				),
			),

			Run:crate::Validate::Check::Dependency_Pins::Run,
		},
		Validator::Struct {
			Name:"test-applicability",

			Description:"Upstream test applicability overlay and owners",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Test_Applicability.rs",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Behavior/test_applicability_rejects_structural_violations.rs#test_applicability_rejects_structural_violations")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Test_Applicability.rs",
				),

				Declare_File(
					"Element/Rest/Test/Upstream/Applicability/land.json",
				),
			),

			Run:crate::Validate::Check::Test_Applicability::Run,
		},
		Validator::Struct {
			Name:"inventory-drift",

			Description:"Authored inventory drift",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Inventory_Drift.rs",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Ownership/inventory_drift_flags_swallow_policy_and_directory_fence_drift.rs#inventory_drift_flags_swallow_policy_and_directory_fence_drift")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Inventory_Drift.rs",
				),

				Declare_File(
					"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",
				),

				Declare_File(
					"Element/Wind/Source/Transport/Generated/SurfaceDescriptor.ts",
				),

				Declare_File("Element/Sky/Source/Generated/Asset/Themes.ts"),

				Declare_File("Substrate/Hosted/Source/MIME/FromExtension.rs"),

				Declare_File(
					"Element/Mountain/Configuration/Generated/Asset/Tables.rs",
				),

				Declare_File(
					"Element/Maintain/Runtime/Source/Runtime/Walk/Skip",
				),

				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Shell/Skip.rs",
				),

				Declare_File(
					"Element/Maintain/RunWatcher/Source/Skip.rs",
				),

				Declare_File(
					"Element/Exchange/Configuration/Source/Atlas/Skip.rs",
				),

				Declare_File(
					"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Swallow.rs",
				),

				Declare_Digest(
					"Target/Knowledge.redb#DerivedContributionRegistry",
				),

				Declare_Digest(
					"Target/Knowledge.redb#DerivedMainThreadProtocol",
				),
			),

			Run:crate::Validate::Check::Inventory_Drift::Run,
		},
		Validator::Struct {
			Name:"generator-scripts",

			Description:"No maintained generator or wrapper scripts under Element",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Ownership_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Generator_Scripts.rs",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Ownership/generator_scripts_flags_maintained_generators_and_wrappers_and_skips_generated_and_tests.rs#generator_scripts_flags_maintained_generators_and_wrappers_and_skips_generated_and_tests")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Generator_Scripts.rs",
				),

				Declare_File("Element/**/*.mjs"),

				Declare_File("Element/**/*.js"),

				Declare_File("Element/**/*.cjs"),

				Declare_File("Element/*.mjs"),

				Declare_File("Element/*.js"),

				Declare_File("Element/*.cjs"),
			),

			Run:crate::Validate::Check::Generator_Scripts::Run,
		},
		Validator::Struct {
			Name:"duplicate-guard",

			Description:"No local test guard or fixture-helper redefinitions where shared TestSupport owners fit",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Ownership_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Duplicate_Guard.rs",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Scan/duplicate_guard_reports_local_guards_and_accepts_shared_owners.rs#duplicate_guard_reports_local_guards_and_accepts_shared_owners")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Duplicate_Guard.rs",
				),

				Declare_File("Element/*/Test/**"),

				Declare_File("Substrate/*/Test/**"),
			),

			Run:crate::Validate::Check::Duplicate_Guard::Run,
		},
		Validator::Struct {
			Name:"json-boundary",

			Description:"JSON is only used at wire, fixture or report boundaries",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Ownership_Invariant,

			Source:"Element/Maintain/Configuration/Source/Ownership/Contract.rs#Finding_Internal_JSON",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Ownership/Tests.rs#Check_Refuses_Internal_JSON")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/JSON_Boundary.rs",
				),

				Declare_File(".config/land/generated"),

				Declare_File("Element/**/Generated/**"),

				Declare_File("Element/**/Generated"),

				Declare_File("Element/Maintain/Model"),

				Declare_File("Element/Maintain/Configuration/Validate"),
			),

			Run:crate::Validate::Check::JSON_Boundary::Run,
		},
		Validator::Struct {
			Name:"boundary-tokens",

			Description:"Protocol handlers decode JSON through the shared boundary runtime, not raw JSON.parse/serde_json",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Bug_Class_Rule,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Boundary_Tokens.rs",

			Unit_Tests:&[],

			Vitest_Tests:const { &[Anchor::Test::Fn("Element/Wind/Test/BoundaryCodec.test.ts", "DecodeJSON rejects malformed, forbidden and over-depth payloads")] },

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Scan/boundary_tokens_flags_new_raw_parses_and_ratchets_only_justified_legacy_files.rs#boundary_tokens_flags_new_raw_parses_and_ratchets_only_justified_legacy_files")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Boundary_Tokens.rs",
				),

				Declare_File("Element/Cocoon/Source/Protocol/Reverse"),

				Declare_File("Element/Cocoon/Source/Protocol/Server"),

				Declare_File("Element/Cocoon/Source/Protocol/Relay"),

				Declare_File("Element/Cocoon/Source/Protocol/Drive"),

				Declare_File("Element/Cocoon/Source/Debug/Server"),

				Declare_File("Element/Cocoon/Source/Configuration"),

				Declare_File(
					"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Worker/Entry",
				),

				Declare_File("Element/Wind/Source/Service/gRPCChannelClient"),

				Declare_File("Element/Wind/Source/Transport/Codec"),

				Declare_File(
					"Element/Wind/Source/Service/MistWebSocketTransport",
				),

				Declare_File("Element/Sky/Source/Function/Sky/Bridge"),

				Declare_File("Element/Sky/Source/Function/RestBundle"),

				Declare_File(
					"Element/Rest/Configuration/Source/Rewrite/Polyfill",
				),

				Declare_File(
					"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol",
				),

				Declare_File(
					"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Handler",
				),

				Declare_File(
					"Element/Mountain/Configuration/Source/IPC/ChannelServer",
				),

				Declare_File(
					"Element/Mountain/Configuration/Source/IPC/TauriIPCServer",
				),

				Declare_File(
					"Element/Mountain/Configuration/Source/Vine/Server",
				),
			),

			Run:crate::Validate::Check::Boundary_Tokens::Run,
		},
		Validator::Struct {
			Name:"certificate-literals",

			Description:"Certificates are built and rendered through Hosted::Provenance::Emit, not literal builders",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Bug_Class_Rule,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Certificate_Literals.rs",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Provenance/Coverage/CoverageRequiresExplicitCertificatePolicy.rs#CoverageRequiresExplicitCertificatePolicy")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Certificate_Literals.rs",
				),

				Declare_File("Element/Maintain/Configuration/Source/"),

				Declare_File("Element/Maintain/Derive/Source"),

				Declare_File("Element/Maintain/DeriveEditor/Source"),

				Declare_File("Element/Maintain/DeriveChannel/Source"),

				Declare_File("Element/Maintain/DeriveSkyChannel/Source"),

				Declare_File("Element/Maintain/DeriveHandler/Source"),

				Declare_File("Element/Maintain/DeriveDTO/Source"),

				Declare_File("Element/Maintain/DeriveReverse/Source"),

				Declare_File("Element/Maintain/DeriveTransport/Source"),

				Declare_File("Element/Maintain/DeriveImplementation/Source"),

				Declare_File("Element/Maintain/DeriveRun/Source"),

				Declare_File("Element/Maintain/DeriveFactKeys/Source"),

				Declare_File("Element/Maintain/DeriveDiscard/Source"),

				Declare_File("Element/Maintain/DeriveRuntime/Source"),

				Declare_File("Element/Maintain/DeriveTrack/Source"),

				Declare_File("Element/Maintain/Implementation/Source"),

				Declare_File("Element/Rest/Configuration/Source"),

				Declare_File("Element/Common/Configuration/Source"),

				Declare_File("Element/Exchange/Configuration/Source"),

				Declare_File("Element/Mountain/Configuration/Source"),

				Declare_File("Substrate/Store/Source"),

				Declare_File("Substrate/Hosted/Source"),

				Declare_File("Substrate/Eliminate/Source"),
			),

			Run:crate::Validate::Check::Certificate_Literals::Run,
		},
		Validator::Struct {
			Name:"silent-failure",

			Description:"No swallowed failures in first-party source",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Bug_Class_Rule,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Scan/silent_failure_ratchet_flags_regressions_and_requires_an_explicit_justified_baseline.rs#silent_failure_ratchet_flags_regressions_and_requires_an_explicit_justified_baseline")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs"),

				Declare_File("Element/Maintain/Configuration/Validate/Baseline/silent-failure.json"),

				Declare_File("Element/Cocoon/Source"),

				Declare_File("Element/Wind/Source"),

				Declare_File("Element/Common/TypeScript"),

				Declare_File("Element/Sky/Source"),

				Declare_File("Substrate/Hosted/Source"),

				Declare_File("Substrate/Factory/Source"),

				Declare_File("Element/Mountain/Configuration/Source/IPC"),

				Declare_File("Element/Mountain/Configuration/Source/RPC"),

				Declare_File("Element/Mountain/Configuration/Source/Track"),

				Declare_File("Element/Mountain/Configuration/Source/RunTime"),

				Declare_File("Element/Mountain/Configuration/Source/Environment/Transport"),

				Declare_File("Element/Mountain/Configuration/Source/Environment/Interface"),
			),

			Run:crate::Validate::Check::Silent_Failure::Run,
		},
		Validator::Struct {
			Name:"main-thread-policy",

			Description:"MainThread protocol policy invariants",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/MainThreadPolicy.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol/Tests/Contract/RejectsMissingExplicitFields.rs", "Contract_Rejects_Missing_Explicit_Contract_Fields")] },

			Vitest_Tests:const { &[Anchor::Test::Fn("Element/Cocoon/Test/MainThreadOwnership.test.ts", "counts the explicit contract and classifies all 35 language registrations as StockRenderer")] },

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol/Tests/Contract/RejectsMissingExplicitFields.rs#Contract_Rejects_Missing_Explicit_Contract_Fields")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/MainThreadPolicy.rs"),

				Declare_File("Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol"),

				Declare_Digest("Target/Knowledge.redb#Upstream.VSCodeProtocol"),

				Declare_Digest("Target/Knowledge.redb#DerivedMainThreadProtocol"),
			),

			Run:crate::Validate::Check::MainThreadPolicy::Run,
		},
		Validator::Struct {
			Name:"ownership",

			Description:"Generated artifact ownership map, declared consumers, internal-JSON drift and relative size budgets/ratchets",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Ownership_Invariant,

			Source:"Element/Maintain/Configuration/Source/Ownership/Contract.rs#Finding_Artifact_Without_Producer",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Ownership/Tests.rs#Check_Refuses_Artifact_Without_Producer")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Ownership"),

				Declare_File("Element/Maintain/Configuration/Source/Ownership.rs"),

				Declare_File("Element/Maintain/Configuration/Ownership/SizeBaseline.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Registry.rs"),

				Declare_File("Element/Maintain/GeneratorRegistry/Source"),

				Declare_File("Element/Maintain/Configuration/Source/Registry"),

				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/JSON_Boundary.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Bundle_DCE.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Build/Driver/CLI/Size"),

				Declare_File("Element/Maintain/WorkspaceTopology/Source"),

				Declare_File("Substrate/Hosted/Source/Cache/Shared.rs"),

				Declare_File("Substrate/Hosted/Source/Stage/Budget.rs"),

				Declare_File(".config/land/generated"),

				Declare_Owner("Maintain"),

				Declare_Owner("Exchange"),

				Declare_Owner("Common"),
			),

			Run:crate::Ownership::Check::Validate,
		},
		Validator::Struct {
			Name:"build-order",

			Description:"Producer and stage build-order graph is acyclic and declares every generated input",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Ownership_Invariant,

			Source:"Element/Maintain/Configuration/Source/Build/Order.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Build/Order/Tests.rs", "Stages_Derive_Export_And_Legacy_Order_From_Declarations")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Build/Order/Tests.rs#Check_Refuses_Producer_Cycle")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Build/Order.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Build/Order"),

				Declare_File("Element/Maintain/Configuration/Source/Registry.rs"),

				Declare_File("Element/Maintain/GeneratorRegistry/Source"),

				Declare_File("Element/Maintain/Configuration/Source/Registry"),

				Declare_File(".config/land/generated"),
			),

			Run:crate::Build::Order::Validate,
		},
		Validator::Struct {
			Name:"workspace-topology",

			Description:"Workspace topology: package exports/dependencies, tsconfig paths, source aliases, Cargo members/workspace dependencies and crate edges match the derived topology",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Ownership_Invariant,

			Source:"Element/Maintain/WorkspaceTopology/Source/Library.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/WorkspaceTopology/Source/Tests.rs", "Relative_Path_Resolves_Source_Alias_Targets")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Ownership/workspace_topology_audit_flags_export_tsconfig_cargo_member_and_workspace_dependency_drift.rs#workspace_topology_audit_flags_export_tsconfig_cargo_member_and_workspace_dependency_drift")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/WorkspaceTopology/Source"),

				Declare_File("Cargo.toml"),

				Declare_File("Element/*/package.json"),

				Declare_File("Element/*/Cargo.toml"),

				Declare_File("Substrate/*/Cargo.toml"),

				Declare_File("Element/Common/package.json"),

				Declare_File("Element/Wind/package.json"),

				Declare_File("Element/Sky/package.json"),

				Declare_File("Element/Cocoon/package.json"),

				Declare_File("Element/Rest/package.json"),

				Declare_File("Element/Worker/package.json"),

				Declare_File("Element/Echo/package.json"),
			),

			Run: ::WorkspaceTopology::Check::Validate,
		},
		Validator::Struct {
			Name:"environment-registry",

			Description:"Environment registry rows are unique and raw std::env::var/process.env reads stay ratcheted outside Hosted::Environment::Read and the generated EnvironmentRegistry/Reader.ts read/write helpers (the raw-read scan/baselines are owned by Build_Environment_Read_Check)",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Environment_Registry.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Environment_Registry.rs", "mountain_consumers_resolve_the_generated_environment")] },

			Vitest_Tests:const { &[Anchor::Test::Fn("Element/Common/tests/EnvironmentRegistry.test.ts", "re-exports the compact reader/writer and owner modules from the main projection")] },

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Behavior/environment_registry_flags_new_raw_reads.rs#environment_registry_flags_new_raw_reads")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Environment_Registry.rs"),

				Declare_File("Element"),

				Declare_File("Substrate"),

				Declare_File("Element/Mountain/Configuration/Source"),

				Declare_File("Element/Mountain/Configuration/Build.rs"),
			),

			Run:crate::Validate::Check::Environment_Registry::Run,
		},
		Validator::Struct {
			Name:"verification-matrix",

			Description:"Typed verification matrix: every invariant has a check, every probe has a negative control, and every registered validator and packaged conformance scenario is mapped",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/VerificationMatrix.rs",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/VerificationMatrix/Tests.rs#Probe_Without_Negative_Control_Fails")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/VerificationMatrix"),

				Declare_File("Element/Maintain/Configuration/Source/Gate.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Gate/Checks.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Gate/Derivation.rs"),

				Declare_File("Element/Maintain/Configuration/Source/VerificationMatrix.rs"),

				Declare_File("Element/Maintain/VerificationMatrix/Source"),

				Declare_File("Element/Maintain/Configuration/Source/Registry.rs"),

				Declare_File("Element/Maintain/GeneratorRegistry/Source"),

				Declare_File("Element/Maintain/Configuration/Source/Registry"),

				Declare_File("Element/Maintain/Scenario/Source/Builtin.rs"),

				Declare_File("Element/Maintain/Scenario/Source/Definition"),
			),

			Run:crate::Validate::Check::Verification_Matrix::Run,
		},
		Validator::Struct {
			Name:"object-ownership",

			Description:"Per-object ownership family contract, runtime registries, generated projections and command-id uniqueness",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Bug_Class_Rule,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Object_Ownership.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Common/Configuration/Source/ObjectOwnership/Test.rs", "Authored_Table_Validates_And_Covers_Every_Family")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Common/Configuration/Source/ObjectOwnership/Test.rs#Duplicate_Prefix_And_Missing_Family_Are_Refused")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Object_Ownership.rs"),

				Declare_File("Element/Maintain/CodegenObjectOwnership/Source/ObjectOwnership.rs"),

				Declare_File("Element/Common/Configuration/Source/Generated/ObjectOwnership.rs"),

				Declare_File("Element/Common/TypeScript/Generated/ObjectOwnership.ts"),

				Declare_File("Element/Mountain/Configuration/Generated/Rest/Commands.rs"),

				Declare_File("Element/Mountain/Configuration/Generated/ContributionRegistry.rs"),

				Declare_File("Element/Common/Configuration/Source/ObjectOwnership"),
			),

			Run:crate::Validate::Check::Object_Ownership::Run,
		},
		Validator::Struct {
			Name:"readiness-literals",

			Description:"Readiness timeout/retry values come from the authored policy and raw polling timers are ratcheted",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Bug_Class_Rule,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Readiness_Literals.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Substrate/Hosted/Test/Policy.rs", "Retries_Transient_Failure_With_Bounded_Backoff")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Substrate/Hosted/Test/Policy.rs#Authored_Operation_Classes_Back_Class_Ceilings")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Readiness_Literals.rs"),

				Declare_File("Element/Common/TypeScript/Function/CoordinateReadiness.ts"),

				Declare_File("Element/Sky/Source/Function/Sky/Bridge"),

				Declare_File("Element/Sky/Source/Workbench/Boot/Function"),

				Declare_File("Element/Cocoon/Source/Protocol/Relay/Function/Flow/Limits.ts"),

				Declare_File("Element/Cocoon/Source/Protocol/Server/Function/ExtHost/DocumentRelayReadiness.ts"),

				Declare_File("Element/Cocoon/Source/Telemetry/OTLPBridge/Function/CaptureSpan.ts"),

				Declare_File("Element/Cocoon/Source/Protocol/Reverse/Language/Feature/Function/RetryMissingDocument.ts"),

				Declare_File("Element/Cocoon/Source/Protocol/EditorFlow/Editor/Function/ResolveEditorIDForURI.ts"),

				Declare_File("Element/Cocoon/Source/Protocol/Relay/Function/Transport/CreateRelay.ts"),

				Declare_File("Element/Cocoon/Source/Protocol/ReverseDefaults/Function/WaitForExtensionHostStorageFlush.ts"),

				Declare_File("Element/Cocoon/Source/Protocol/Server/Function/Notification/RelayNotificationToMountain.ts"),

				Declare_File("Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts"),

				Declare_File("Element/Mountain/Configuration/Source/Binary/Host/DebugREPL/Forms"),

				Declare_File("Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/ReactorBestEffort/Config.rs"),

				Declare_File("Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Helpers/SearchLane.rs"),
			),

			Run:crate::Validate::Check::Readiness_Literals::Run,
		},
		Validator::Struct {
			Name:"port-channel-literals",

			Description:"Fixed endpoint ports and canonical channel wires come from generated owners, not raw literals",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Bug_Class_Rule,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Port_Channel_Literals.rs",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Scan/port_channel_literals_flags_raw_literals_and_skips_tests_and_comments.rs#port_channel_literals_flags_raw_literals_and_skips_tests_and_comments")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Port_Channel_Literals.rs",
				),

				Declare_File("Element"),

				Declare_File("Substrate"),

				Declare_File(
					"Element/Common/Configuration/Source/Endpoint/Table.rs",
				),

				Declare_File(
					"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
				),

				Declare_File(
					"Element/Common/Configuration/Source/Workbench/IPC/SkyEvent.rs",
				),

				Declare_File("Element/Wind/Source/IPC/Channel.ts"),

				Declare_File("Element/Wind/Source/IPC/Channel.Constants.ts"),

				Declare_File("Element/Wind/Source/IPC/Channel.Table.ts"),

				Declare_File("Element/Wind/Source/IPC/SkyEvent.ts"),
			),

			Run:crate::Validate::Check::Port_Channel_Literals::Run,
		},
		Validator::Struct {
			Name:"duplicate-identity",

			Description:"Provider-registration, ownership, channel and static DOM identity tables carry one row per key",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Bug_Class_Rule,

			Source:"Element/Maintain/Scenario/Source/Conformance.rs",

			Unit_Tests:&[],

			Vitest_Tests:const { &[Anchor::Test::Fn("Element/Sky/Test/BridgeOwnership.test.ts", "Bridge registers one listener per channel")] },

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Scenario/Conformance/Evaluates_Conformance_Invariants.rs#Evaluates_Conformance_Invariants")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Duplicate_Identity.rs",
				),

				Declare_File(
					"Element/Maintain/CodegenObjectOwnership/Source/ObjectOwnership.rs",
				),

				Declare_File(
					"Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs",
				),

				Declare_File("Element/Maintain/CodegenSync/Source/Sync.rs"),

				Declare_File(
					"Element/Common/TypeScript/Generated/ProviderRegistration/ProviderRegistration.ts",
				),

				Declare_File(
					"Element/Common/TypeScript/Generated/ObjectOwnership.ts",
				),

				Declare_File("Element/Wind/Source/IPC/Channel.Table.ts"),

				Declare_File("Element/Wind/Source/IPC/SkyEvent.ts"),

				Declare_File(
					"Element/Sky/Source/Function/Generated/SkyChannels.ts",
				),

				Declare_File(
					"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters",
				),

				Declare_File(
					"Element/Common/Configuration/Source/Provider/Registration.rs",
				),

				Declare_File("Element/Common/Configuration/Source/Provider"),

				Declare_File("Element/Sky/Source/**/*.astro"),

				Declare_File("Element/Sky/Source/*.astro"),
			),

			Run:crate::Validate::Check::Duplicate_Identity::Run,
		},
		Validator::Struct {
			Name:"doc-links",

			Description:"Authored Markdown generated-path references resolve to existing or declared artifacts",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Bug_Class_Rule,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Doc_Links.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Doc_Links.rs", "GeneratedReferencesExcludeTemplatesAndUpstreamPaths")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Validate/Check/Doc_Links.rs#GeneratedReferencesExcludeTemplatesAndUpstreamPaths")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Doc_Links.rs",
				),

				Declare_File("*.md"),

				Declare_File("Documentation/*.md"),

				Declare_File("Documentation/**/*.md"),

				Declare_File("Element/*.md"),

				Declare_File("Element/**/*.md"),

				Declare_File("Substrate/*.md"),

				Declare_File("Substrate/**/*.md"),

				Declare_File("Element/**/Generated/**"),

				Declare_File(".config/land/generated"),

				Declare_File(
					"Element/Maintain/Configuration/Source/Registry.rs",
				),

				Declare_File("Element/Maintain/GeneratorRegistry/Source"),

				Declare_File("Element/Maintain/Configuration/Source/Registry"),
			),

			Run:crate::Validate::Check::Doc_Links::Run,
		},
		Validator::Struct {
			Name:"session-scope",

			Description:"Module-level mutable maps in bridge/relay paths are registered session state or ratcheted legacy rows",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Bug_Class_Rule,

			Source:"Element/Common/tests/SessionScope.test.ts",

			Unit_Tests:&[],

			Vitest_Tests:const { &[Anchor::Test::Fn("Element/Common/tests/SessionScope.test.ts", "two restarts leave no stale handles, providers or terminal owners")] },

			Negative_Controls:const { &[Anchor::Vitest_Control::Fn("Element/Common/tests/SessionScope.test.ts#two restarts leave no stale handles, providers or terminal owners")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Session_Scope.rs",
				),

				Declare_File("Element/Cocoon/Source/Protocol/Relay"),

				Declare_File("Element/Cocoon/Source/Protocol/Server"),

				Declare_File("Element/Cocoon/Source/Protocol/EditorFlow"),

				Declare_File("Element/Cocoon/Source/Protocol/Ownership"),

				Declare_File("Element/Wind/Source/Function/MessagePort"),

				Declare_File("Element/Wind/Source/FileSystem/Implementation"),

				Declare_File("Element/Sky/Source/Function/Sky/Bridge"),

				Declare_File(
					"Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider",
				),

				Declare_File(
					"Element/Mountain/Configuration/Source/Environment/Transport/StorageProvider",
				),

				Declare_File(
					"Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState",
				),

				Declare_File(
					"Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement",
				),

				Declare_File("Substrate/Hosted/Source/SessionScope.rs"),

				Declare_File(
					"Element/Common/TypeScript/Function/SessionScope.ts",
				),
			),

			Run:crate::Validate::Check::Session_Scope::Run,
		},
		Validator::Struct {
			Name:"execution-spawn",

			Description:"Raw spawn, runtime, pool and process construction live in Hosted::Execution, not per-Element sites",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Bug_Class_Rule,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Execution_Spawn.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Substrate/Hosted/Test/Process.rs", "Captures_Stdout_And_Exit_Code")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Behavior/execution_spawn_flags_new_raw_construction_and_ratchets_legacy_files.rs#execution_spawn_flags_new_raw_construction_and_ratchets_legacy_files")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Execution_Spawn.rs",
				),

				Declare_File("Element"),

				Declare_File("Substrate"),
			),

			Run:crate::Validate::Check::Execution_Spawn::Run,
		},
		Validator::Struct {
			Name:"reload-lifecycle",

			Description:"Reload and restart flows use the ordered lifecycle owner phases",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Bug_Class_Rule,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Reload_Lifecycle.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Mountain/Configuration/Source/RunTime/Lifecycle/Test.rs", "Canonical_Order_Is_Quiesce_Through_Restore")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Behavior/reload_lifecycle_rejects_missing_owner_misordered_phases_and_bypassed_handlers.rs#reload_lifecycle_rejects_missing_owner_misordered_phases_and_bypassed_handlers")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Reload_Lifecycle.rs",
				),

				Declare_File(
					"Element/Mountain/Configuration/Source/RunTime/Lifecycle",
				),

				Declare_File(
					"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionHost/StarterKill.rs",
				),

				Declare_File(
					"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Host/Process/Relaunch.rs",
				),

				Declare_File(
					"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Editor/Workspaces/EnterWorkSpace.rs",
				),

				Declare_File(
					"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionHost/DebugServiceReload/Dispatch/Fn.rs",
				),
			),

			Run:crate::Validate::Check::Reload_Lifecycle::Run,
		},
		Validator::Struct {
			Name:"bbtree-adoption",

			Description:"First-party stateful and derived collections use bbtree BBTreeMap/BBTreeSet instead of std BTreeMap/BTreeSet/HashMap/HashSet (documented exceptions only), and generated templates and generated Rust outputs emit bbtree maps",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Bug_Class_Rule,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/BBTree_Adoption.rs",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/BBTree/bbtree_adoption_flags_std_maps_and_allows_bbtree_and_strings.rs#bbtree_adoption_flags_std_maps_and_allows_bbtree_and_strings")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/BBTree_Adoption.rs",
				),

				Declare_File("Substrate"),

				Declare_File("Element"),

				Declare_File("TelemetryStack"),
			),

			Run:crate::Validate::Check::BBTree_Adoption::Run,
		},
		Validator::Struct {
			Name:"whole-file-read",

			Description:"Whole-file reads in Element and Substrate Source do not feed pure hash, compare or copy paths (streaming owners only; contract-required APIs allowlisted with reasons)",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Whole_File_Read.rs",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Scan/whole_file_read_guard_flags_hash_compare_reads_and_accepts_streaming_owners.rs#whole_file_read_guard_flags_hash_compare_reads_and_accepts_streaming_owners")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Whole_File_Read.rs",
				),

				Declare_File("Substrate"),

				Declare_File("Element"),
			),

			Run:crate::Validate::Check::Whole_File_Read::Run,
		},
		Validator::Struct {
			Name:"surface-descriptor",

			Description:"Canonical SurfaceDescriptor rows: every typed VS Code surface member has one row with owner, codec, policy, provenance, state and verification; generated projections are fresh; no hand-written Rust bridge struct exists outside Common::Surface::Runtime",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Surface_Descriptor.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Common/Configuration/Source/Surface/Test.rs", "Descriptor_Rejects_Missing_Owner_And_Duplicate_Address")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Common/Configuration/Source/Surface/Test.rs#Descriptor_Rejects_Missing_Owner_And_Duplicate_Address")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Surface_Descriptor.rs",
				),

				Declare_File("Element/Common/Configuration/Source/Surface.rs"),

				Declare_File("Element/Common/Configuration/Source/Surface"),

				Declare_File(
					"Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceDescriptor.rs",
				),

				Declare_File(
					"Element/Maintain/CodegenTransport/Source/Output/Transport/Fn.rs",
				),

				Declare_File(
					"Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs",
				),

				Declare_File(
					"Element/Wind/Source/Transport/Generated/SurfaceDescriptor.ts",
				),
			),

			Run:crate::Validate::Check::Surface_Descriptor::Run,
		},
		Validator::Struct {
			Name:"surface-capability",

			Description:"Routed capability attribution over SurfaceDescriptor rows: every Common::IPC::Channel::Route::Tier routed IPC/handler/surface member carries the derived capability, tier default, OwnerGate/Tier guard, Rust host owner/implementation/state and concrete tests/derived source anchors, with one Service row per routed capability",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Surface_Capability.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Surface_Capability.rs", "NegativeControlRejectsMisattributedCapabilityRow")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Validate/Check/Surface_Capability.rs#NegativeControlRejectsMisattributedCapabilityRow")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Surface_Capability.rs",
				),

				Declare_File(
					"Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceDescriptor.rs",
				),

				Declare_File(
					"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Tier.rs",
				),

				Declare_File("Element/Maintain/FeatureCore/Source/Service.rs"),

				Declare_File("Element/Maintain/FeatureCore/Source/Registry.rs"),
			),

			Run:crate::Validate::Check::Surface_Capability::Run,
		},
		Validator::Struct {
			Name:"hand-defined",

			Description:"No new hand-defined fact tables in VS Code fact domains: existing authored or pending-migration tables are owned baseline exceptions with a derived-source replacement; stale exceptions warn",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Hand_Defined.rs",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Store/hand_defined_flags_new_table_and_stale_baseline.rs#hand_defined_flags_new_table_and_stale_baseline")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Hand_Defined.rs",
				),

				Declare_File("Element/Maintain/FeatureCore/Source"),

				Declare_File("Element/Maintain/DecisionPolicy/Source"),

				Declare_File("Element/Maintain/DeriveHandler/Source"),

				Declare_File(
					"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route",
				),

				Declare_File("Element/Common/Configuration/Source/Provider"),

				Declare_File("Element/Common/Configuration/Source/ObjectOwnership"),

				Declare_File(
					"Element/Common/Configuration/Source/Surface/Closure/Conform.rs",
				),
			),

			Run:crate::Validate::Check::Hand_Defined::Run,
		},
		Validator::Struct {
			Name:"shape-exhaustiveness",

			Description:"Every canonical VS Code shape family (TS declarations, MainThread shapes, transport entries/channels, EffectClaims, providers, objects, context keys, FeatureGraph build/profile rows, Surface rows, Swallow policy, contributions, upstream version) maps to a SurfaceDescriptor row; missing/extra/unrepresented shapes and Missing/Stub implementations fail closed",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Shape_Exhaustiveness.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Shape_Exhaustiveness.rs", "Missing_Addresses_Reports_Missing_Shape_And_Accepts_Present_Shape")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Store/shape_exhaustiveness_fails_closed_without_facts.rs#shape_exhaustiveness_fails_closed_without_facts")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Shape_Exhaustiveness.rs",
				),

				Declare_File("Element/Common/Configuration/Source/Surface.rs"),

				Declare_File("Element/Common/Configuration/Source/Surface"),

				Declare_File(
					"Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceDescriptor.rs",
				),

				Declare_File(
					"Element/Maintain/CodegenTransport/Source/Output/Transport/Fn.rs",
				),

				Declare_File(
					"Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs",
				),

				Declare_File(
					"Element/Wind/Source/Transport/Generated/SurfaceDescriptor.ts",
				),
			),

			Run:crate::Validate::Check::Shape_Exhaustiveness::Run,
		},
		Validator::Struct {
			Name:"container-measurement",

			Description:"Container single-unit measurement, closed dimensions, coverage, fulfillment, impact, capacity and budget gates over the canonical Carrier/Container measurement owner",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Container_Measurement.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Container_Measurement.rs", "NegativeControlRejectsAdHocCounterRowAndViolatedLaw")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Validate/Check/Container_Measurement.rs#NegativeControlRejectsAdHocCounterRowAndViolatedLaw")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Container_Measurement.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Container_Scan.rs"),

				Declare_File("Substrate"),

				Declare_File("Element/Common/Configuration/Source/Notice.rs"),
			),

			Run:crate::Validate::Check::Container_Measurement::Run,
		},
		Validator::Struct {
			Name:"container-placeholder",

			Description:"Placeholder typed-hole states, Required/Expected, Resolution/Fallback and unresolved Missing/Stub allowance gates over the canonical Carrier/Container Placeholder owner",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Container_Placeholder.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Container_Placeholder.rs", "NegativeControlRejectsNullAndUnresolvedLinkTargets")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Validate/Check/Container_Placeholder.rs#NegativeControlRejectsNullAndUnresolvedLinkTargets")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Container_Placeholder.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Container_Scan.rs"),

				Declare_File("Substrate"),

				Declare_File("Element/Common/Configuration/Source/Notice.rs"),
			),

			Run:crate::Validate::Check::Container_Placeholder::Run,
		},
		Validator::Struct {
			Name:"container-ownership",

			Description:"One owner per Carrier/Container concept, Common::Notice re-export, and no parallel roots or legacy shims (SurfaceTaxonomy, Surface::Graph/Schema/Closure, NoticeCompat/NoticeEdge/NoticeNode/NoticeGap, FacetDescriptor, TypedGraph/TypedNode/TypedEdge)",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Container_Ownership.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Container_Ownership.rs", "NegativeControlRejectsParallelRootAndLegacyShim")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Validate/Check/Container_Ownership.rs#NegativeControlRejectsParallelRootAndLegacyShim")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Container_Ownership.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Container_Scan.rs"),

				Declare_File("Element"),

				Declare_File("Substrate"),
			),

			Run:crate::Validate::Check::Container_Ownership::Run,
		},
		Validator::Struct {
			Name:"container-catalog",

			Description:"Canonical Carrier/Container/Placeholder/measurement/Ontology catalog inventory, one owner per symbol and closed-enum ALL/As_Str/From_Str coverage, fulfillment, impact, capacity and budget gates",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Container_Catalog.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Container_Catalog.rs", "NegativeControlRejectsMissingTypeAndOpenEnum")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Validate/Check/Container_Catalog.rs#NegativeControlRejectsMissingTypeAndOpenEnum")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Container_Catalog.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Container_Measurement.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Container_Scan.rs"),

				Declare_File("Substrate"),

				Declare_File("Element/Common/Configuration/Source/Notice.rs"),
			),

			Run:crate::Validate::Check::Container_Catalog::Run,
		},
		Validator::Struct {
			Name:"ontology-classification",

			Description:"Canonical Type Ontology owner, closed MetaType/TypeFamily/TypeCategory/TypeRole/Capability/TypeRelation labels, Link<R>-based relations, typed migration manifest and no stringly properties or inheritance tree",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Ontology_Classification.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Ontology_Classification.rs", "NegativeControlRejectsInvalidMigrationManifestRows")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Validate/Check/Ontology_Classification.rs#NegativeControlRejectsInvalidMigrationManifestRows")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Ontology_Classification.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Container_Scan.rs"),

				Declare_File("Element/Maintain/DeriveTransport/Source/Transport/Project/TypeShape.rs"),

				Declare_File("Element/Common/Configuration/Source/Generated/TypeDescriptorCatalog.rs"),

				Declare_File("Substrate"),

				Declare_File("Element"),

				Declare_File("TelemetryStack"),

				Declare_File("Element/Common/Configuration/Source"),

				Declare_File("Element/Maintain/Configuration/Source/Validate"),
			),

			Run:crate::Validate::Check::Ontology_Classification::Run,
		},
		Validator::Struct {
			Name:"self-solution",

			Description:"Self-solution register laws, digest-keyed fixed point S = Realize(SystemDescriptor(S)), VS Code Rust/Node parity obligations, realization conformance checks, coverage/fulfillment and explicit residual gap Placeholders over the canonical Carrier/Ontology/SelfSolution owner",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Self_Solution.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Self_Solution.rs", "NegativeControlRejectsUnstableFixedPointAndUnprovenParity")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Validate/Check/Self_Solution.rs#NegativeControlRejectsUnstableFixedPointAndUnprovenParity")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Self_Solution.rs"),

				Declare_File("Substrate/Carrier/Source/Ontology/SelfSolution.rs"),

				Declare_File("Substrate/Carrier/Source/Ontology/SelfSolution"),

				Declare_File("Substrate/Carrier/Source/Ontology.rs"),

				Declare_File("Substrate/Carrier/Source/ConnectorModel.rs"),

				Declare_File("Substrate/Carrier/Source/RelationModel.rs"),

				Declare_File("Substrate/Carrier/Source/Ontology/Relations.rs"),

				Declare_File("Element/Common/Configuration/Source/NoticeSupport.rs"),

				Declare_File("Element/Common/Configuration/Source/Notice.rs"),
			),

			Run:crate::Validate::Check::Self_Solution::Run,
		},
		Validator::Struct {
			Name:"carrier-knowledge",

			Description:"Persisted Container/Carrier knowledge families (Container, ContainerChannel, ContainerRoute, ContainerDelivery, ContainerFacet, ContainerPlaceholder, ContainerMeasurement) satisfy row validation, facet/measurement subject resolution, channel identity/resolution and placeholder laws via Store::Knowledge::Carrier::Audit",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Carrier_Knowledge.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Carrier_Knowledge.rs", "NegativeControlRejectsCarrierKnowledgeFindings")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Validate/Check/Carrier_Knowledge.rs#NegativeControlRejectsCarrierKnowledgeFindings")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Carrier_Knowledge.rs"),

				Declare_File("Element/Common/Configuration/Source/Knowledge/Carrier.rs"),

				Declare_File("Substrate/Store/Source/Knowledge/Carrier"),

				Declare_File("Substrate/Store/Source/Knowledge/Carrier.rs"),
			),

			Run:crate::Validate::Check::Carrier_Knowledge::Run,
		},
		Validator::Struct {
			Name:"rest-cli-registry",

			Description:"Rest CLI typed verb/Compile-flag registry projection consumed by prepublishOnly.sh generation and Maintain Rest call sites; refuses raw Rest verb strings, raw or unregistered Compile flags and prepublish script drift",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Rest_CLI_Registry.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Rest_CLI_Registry.rs", "NegativeControl_Unregistered_Compile_Flag_And_Raw_Rest_Verb_Are_Rejected")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Validate/Check/Rest_CLI_Registry.rs#NegativeControl_Unregistered_Compile_Flag_And_Raw_Rest_Verb_Are_Rejected")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Rest_CLI_Registry.rs"),

				Declare_File("Element/Rest/Configuration/Source/CLI/Parser/Registry.rs"),

				Declare_File("Element/Rest/Configuration/Source/prepublishOnly.sh"),

				Declare_File("Element/Maintain/Configuration/Source/Build/Driver/Infer/Hook/Parse.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Build/Driver/Infer/Hook/Project.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Build/Driver/Infer/Support/Run_Rest.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Build/Driver/Export/Hook/Compile.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Build/Driver/CLI/Producer/Rest_Producer/ImplProducer.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Build/Driver/CLI/Compile/Compile_Wind.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Build/Driver/CLI/Compile/Compile_Cocoon.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Build/Transaction/Bundle/Handoff/Ensure.rs"),

				Declare_File("Element/Maintain/Watch/Source/Verb.rs"),
			),

			Run:crate::Validate::Check::Rest_CLI_Registry::Run,
		},
		Validator::Struct {
			Name:"functionality-registry",

			Description:"Functionality::Catalog/Validate/Measure and Claims::Validate_All: duplicate IDs/claims, empty owner/source/name/capability, invalid family/plane/primitive labels, Missing/Stub/FallbackOnly rows without explicit Placeholder Containers, missing evidence anchors and unresolved generator/derivation anchors fail closed; Container single-unit measurement (Count/Weight/Coverage/Fulfillment/Support_Score/Disabled) uses ContainerCount/ContainerRatio/ContainerScore; procedural Carrier::ContractModel coverage (closed families from Define_Closed_Module metadata, FunctionalityRegistry→TypeRegistry descriptor projection, absence/measurement/projection/coverage laws) is emitted and required complete; persisted FunctionalityRegistry Derived rows (Producer Maintain.Functionality, v2 canonical slots, codec round trip, catalog count, persisted-row equality) validate through Derivation::Functionality::Rows/Publish",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Functionality_Registry.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Functionality_Registry.rs", "NegativeControlRejectsDuplicateEmptyUnanchoredAndPlaceholderRows")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Validate/Check/Functionality_Registry.rs#NegativeControlRejectsDuplicateEmptyUnanchoredAndPlaceholderRows")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Functionality_Registry.rs",
				),

				Declare_File(
					"Element/Maintain/Configuration/Source/Functionality.rs",
				),

				Declare_File(
					"Element/Maintain/Configuration/Source/Functionality/Claims.rs",
				),

				Declare_File(
					"Substrate/Carrier/Source/FunctionalityModel.rs",
				),

				Declare_File(
					"Substrate/Carrier/Source/ContractModel.rs",
				),

				Declare_File(
					"Substrate/Carrier/Source/PlaceholderModel.rs",
				),

				Declare_File("Element/Common/Configuration/Source/Notice.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Registry.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Registry"),

				Declare_File("Element/Maintain/Configuration/Source/Derivation/Functionality.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Derivation/Functionality/Projection.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Derivation/Catalog.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Build/Driver/Integrality.rs"),

				Declare_File("Substrate/Store/Source/Derived/Kind.rs"),

				Declare_File("Substrate/Store/Source/Derived/Codec.rs"),

				Declare_File("Substrate/Store/Source/Derived/Schema/All.rs"),

				Declare_File("Substrate/Tabular/Source/Storage/Table/Derived/FunctionalityRegistry.rs"),

				Declare_File("Element/Maintain/GeneratorRegistry/Source"),
			),

			Run:crate::Validate::Check::Functionality_Registry::Run,
		},
		Validator::Struct {
			Name:"framework-register",

			Description:"Canonical framework register laws: unique framework names (one owner per framework), closed status, canonical owner/consumer references, resolved relation targets, required-concept coverage and a fresh rendered Documentation/GitHub/FrameworkRegister.md",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Framework_Register.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Framework_Register.rs", "NegativeControlRejectsDuplicateOwnerlessUnresolvedAndUncoveredRegisters")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Validate/Check/Framework_Register.rs#NegativeControlRejectsDuplicateOwnerlessUnresolvedAndUncoveredRegisters")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Framework_Register.rs"),

				Declare_File("Substrate/Carrier/Source/Ontology/Framework.rs"),

				Declare_File("Element/Maintain/CodegenFramework/Source"),

				Declare_File("Documentation/GitHub/FrameworkRegister.md"),
			),

			Run:crate::Validate::Check::Framework_Register::Run,
		},
		Validator::Struct {
			Name:"alembic-register",

			Description:"Alembic Register laws A1-A8, benchmark validation/alignment, disjoint-set ratio additivity, measure/benchmark/report equality, single-owner scan (no parallel alembic seed table or TypeScript mirror row) and fresh Documentation/GitHub/AlembicRegister.md + Element/Common/TypeScript/Interface/Alembic.ts + Function/Alembic.ts renders from the Carrier Alembic rows",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Alembic_Register.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Alembic_Register.rs", "NegativeControlRejectsViolatedLawAndOutOfRangeRatio")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Validate/Check/Alembic_Register.rs#NegativeControlRejectsViolatedLawAndOutOfRangeRatio")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Alembic_Register.rs"),

				Declare_File("Substrate/Carrier/Source/AlembicModel.rs"),

				Declare_File("Element/Maintain/CodegenFramework/Source"),

				Declare_File("Substrate/Store/Source/Derived/Alembic.rs"),

				Declare_File("Documentation/GitHub/AlembicRegister.md"),

				Declare_File("Element/Common/TypeScript/Interface/Alembic.ts"),

				Declare_File("Element/Common/TypeScript/Function/Alembic.ts"),
			),

			Run:crate::Validate::Check::Alembic_Register::Run,
		},
		Validator::Struct {
			Name:"rename-migration",

			Description:"Manifest-driven rename propagation/drift/uniqueness gate: consumes Migration::Rename Propagation_Map/Verify_Propagation/Upstream_Pins/Is_Pinned/Build_Rename_Batch/Generate_Rename_Certificate/Rename_Coverage, checks renamed-flag and Pin_Upstream exemption parity, Migrated path drift, module-scoped inner-name uniqueness and certificate verification",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Rename_Migration.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Rename_Migration.rs", "NegativeControlRejectsRenameDriftDuplicatesAndBadCertificate")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Validate/Check/Rename_Migration.rs#NegativeControlRejectsRenameDriftDuplicatesAndBadCertificate")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Rename_Migration.rs"),

				Declare_File("Substrate/Carrier/Source/Ontology/Migration/Rename.rs"),

				Declare_File("Substrate/Carrier/Source/Ontology/Migration/Manifest.rs"),

				Declare_File("Substrate/Carrier/Source/Ontology/Migration"),

				Declare_File("Element"),

				Declare_File("Substrate"),

				Declare_File("TelemetryStack"),

				Declare_File("Element/Maintain/Configuration/Source/Rename.rs"),
			),

			Run:crate::Validate::Check::Rename_Migration::Run,
		},
		Validator::Struct {
			Name:"generated-projection-freshness",

			Description:"Generator schema canonical-name validation (CodegenContract Definition.rs emits canonical Land names; Pin_Upstream exemption via Migration::Rename::Is_Pinned/Upstream_Pins) and generated projection freshness (CrossLanguage.rs + CrossLanguage/*.ts fresh renders; uri.d.ts/SourceControlManagement.d.ts no unexempted legacy names); negative controls for legacy names, pin exemptions and stale renders",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Generated_Projection_Freshness.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Validate/Check/Generated_Projection_Freshness.rs", "NegativeControlRejectsLegacySchemaNameAndHonorsPinUpstream")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Configuration/Source/Validate/Check/Generated_Projection_Freshness.rs#NegativeControlRejectsLegacySchemaNameAndHonorsPinUpstream")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Generated_Projection_Freshness.rs"),

				Declare_File("Element/Maintain/CodegenContract/Source/Contract/Families/Definition.rs"),

				Declare_File("Element/Maintain/CodegenContract/Source/Contract/Render.rs"),

				Declare_File("Element/Common/Configuration/Source/Generated/Contract/CrossLanguage.rs"),

				Declare_File("Element/Common/TypeScript/Generated/Contract/CrossLanguage"),

				Declare_File("Element/Wind/Source/Types/Rest/Generated/base/common/uri.d.ts"),

				Declare_File("Element/Sky/Source/Generated/DTO/SourceControlManagement.d.ts"),

				Declare_File("Substrate/Carrier/Source/Ontology/Migration/Rename.rs"),

				Declare_File("Element"),

				Declare_File("Substrate"),

				Declare_File("TelemetryStack"),
			),

			Run:crate::Validate::Check::Generated_Projection_Freshness::Run,
		},
		Validator::Struct {
			Name:"stage-descriptors",

			Description:"Build::Pipeline semantic stage descriptors: one row per Stage in declaration order, unique non-empty ID/Label/Owner/commands/selectors, declared acyclic dependencies and valid Container<BuildStageKind> projections",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Stage_Descriptors.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Configuration/Source/Build/Pipeline/Tests.rs", "Stage_Descriptors_Are_Consistent_And_Project_To_Valid_Containers")] },

			Vitest_Tests:&[],

			Negative_Controls:&[],

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Stage_Descriptors.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Build/Pipeline.rs"),
			),

			Run:crate::Validate::Check::Stage_Descriptors::Run,
		},
		Validator::Struct {
			Name:"connective-match-arms",

			Description:"Workspace-wide match-arm derivation ratchet: no hand-written match arm literal duplicates a Lookup!/Trigger!/Routes!/Keyed! Rows table literal across Substrate/Element; parser-backed token scan reports file, arm line, literal and row line",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Connective_Match_Arms.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Test/Validate/Validator/Store/connective_match_arms_refuses_duplicate_and_accepts_declared_rows.rs", "connective_match_arms_refuses_duplicate_and_accepts_declared_rows")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Store/connective_match_arms_refuses_duplicate_and_accepts_declared_rows.rs#connective_match_arms_refuses_duplicate_and_accepts_declared_rows")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Connective_Match_Arms.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Validate/Rust_Source.rs"),

				Declare_File("Substrate"),

				Declare_File("Element"),
			),

			Run:crate::Validate::Check::Connective_Match_Arms::Run,
		},
		Validator::Struct {
			Name:"factory-shape-definition",

			Description:"Factory Definition.rs shape declaration parity with the compiled shared lexicon: authored L! shape names compile through Factory::Global::Compile::Source and equal the compiled Factory::Global::Compile table, with no missing, extra, duplicate or empty declaration",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Factory_Shape_Definition.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Test/Validate/Validator/Store/factory_shape_definition_checks_authored_parity.rs", "factory_shape_definition_checks_authored_parity")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Store/factory_shape_definition_checks_authored_parity.rs#factory_shape_definition_checks_authored_parity")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Factory_Shape_Definition.rs"),

				Declare_File("Substrate/Factory/Source/Definition.rs"),

				Declare_File("Substrate/Factory/Source/Global/Compile.rs"),

				Declare_File("Substrate/Factory/Source/Global/Compile/Source.rs"),
			),

			Run:crate::Validate::Check::Factory_Shape_Definition::Run,
		},
		Validator::Struct {
			Name:"store-domain-names",

			Description:"Store source domain-name ratchet: no createDecorator/registerChannel identifier or string literal in Substrate/Store/Source; comments and doc attributes are ignored by the parser-backed token scan",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Store_Domain_Names.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Test/Validate/Validator/Store/store_domain_names_flags_tokens_not_comments.rs", "store_domain_names_flags_tokens_not_comments")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Store/store_domain_names_flags_tokens_not_comments.rs#store_domain_names_flags_tokens_not_comments")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Store_Domain_Names.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Validate/Rust_Source.rs"),

				Declare_File("Substrate/Store/Source"),
			),

			Run:crate::Validate::Check::Store_Domain_Names::Run,
		},
		Validator::Struct {
			Name:"store-seal-scratch",

			Description:"Store seal/scratch architecture ratchets: no hand-rolled seal-check token sequences in Substrate/Store/Source outside the canonical owners and typed audit exceptions; no std::env::temp_dir in Substrate/Store/Test outside Support",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Store_Seal_Scratch.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Test/Validate/Validator/Store/store_seal_scratch_ratchet_flags_hand_rolled_patterns.rs", "store_seal_scratch_ratchet_flags_hand_rolled_patterns")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Store/store_seal_scratch_ratchet_flags_hand_rolled_patterns.rs#store_seal_scratch_ratchet_flags_hand_rolled_patterns")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Store_Seal_Scratch.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Validate/Rust_Source.rs"),

				Declare_File("Substrate/Store/Source"),

				Declare_File("Substrate/Store/Test"),
			),

			Run:crate::Validate::Check::Store_Seal_Scratch::Run,
		},
		Validator::Struct {
			Name:"store-terminal-defaults",

			Description:"Store terminal defaults live source-line resolution and exit-shape verification: typed Terminal::Defaults rows have unique non-empty ids and path:line triggers that resolve to non-blank exit-shaped source lines through Every_Exit_Is_Modelled::Is_Exit_Shaped (HardKillCocoon boundary row exempt)",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Store_Terminal_Defaults.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Test/Validate/Validator/Store/store_terminal_defaults_checks_live_exit_lines.rs", "store_terminal_defaults_checks_live_exit_lines")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Store/store_terminal_defaults_checks_live_exit_lines.rs#store_terminal_defaults_checks_live_exit_lines")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Store_Terminal_Defaults.rs"),

				Declare_File("Substrate/Store/Source/Lifecycle/Terminal/Defaults_Decl.rs"),

				Declare_File("Substrate/Store/Source/Build/Check/Run/Boundary/Every_Exit_Is_Modelled.rs"),

				Declare_File("Element/Mountain/Configuration/Source"),

				Declare_File("Element/Cocoon/Source"),

				Declare_File("Element/SideCar/Configuration/Source"),
			),

			Run:crate::Validate::Check::Store_Terminal_Defaults::Run,
		},
		Validator::Struct {
			Name:"tabular-template-lexeme",

			Description:"Tabular template lexeme gate: Substrate/Tabular/Source/Template.rs declares exactly one local L! block named S with no crate-specific atoms or shapes, compiled through Factory::Local::Compile",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source:"Element/Maintain/Configuration/Source/Validate/Check/Tabular_Template_Lexeme.rs",

			Unit_Tests:const { &[Anchor::Test::Fn("Element/Maintain/Test/Validate/Validator/Store/tabular_template_lexeme_accepts_only_local_s.rs", "tabular_template_lexeme_accepts_only_local_s")] },

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Validate/Validator/Store/tabular_template_lexeme_accepts_only_local_s.rs#tabular_template_lexeme_accepts_only_local_s")] },

			Inputs:inputs!(
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Tabular_Template_Lexeme.rs"),

				Declare_File("Element/Maintain/Configuration/Source/Validate/Rust_Source.rs"),

				Declare_File("Substrate/Tabular/Source/Template.rs"),
			),

			Run:crate::Validate::Check::Tabular_Template_Lexeme::Run,
		},
			]
		})
		.as_slice()
}

use ::GeneratorRegistry::Input::Declare_Digest::Fn as Declare_Digest;
use ::GeneratorRegistry::Input::Declare_File::Fn as Declare_File;
use ::GeneratorRegistry::Input::Declare_Owner::Fn as Declare_Owner;
use ::GeneratorRegistry::Input::Input_Declaration::Struct as Input_Declaration;

use super::{Anchor, Derivation, Validator};
