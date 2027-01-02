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
			Name:"duplicate-identity",

			Description:"Provider-registration, ownership and static DOM identity tables carry one row per key",

			Kind: ::VerificationMatrix::Model::Invariant_Kind::Bug_Class_Rule,

			Source:"Element/Maintain/Scenario/Source/Conformance.rs",

			Unit_Tests:&[],

			Vitest_Tests:&[],

			Negative_Controls:const { &[Anchor::Unit_Control::Fn("Element/Maintain/Test/Scenario/Conformance/Evaluates_Conformance_Invariants.rs#Evaluates_Conformance_Invariants")] },

			Inputs:inputs!(
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Duplicate_Identity.rs",
				),

				Declare_File(
					"Element/Maintain/CodegenObjectOwnership/Source/ObjectOwnership.rs",
				),

				Declare_File(
					"Element/Common/TypeScript/Generated/ProviderRegistration/ProviderRegistration.ts",
				),

				Declare_File(
					"Element/Common/TypeScript/Generated/ObjectOwnership.ts",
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

				Declare_File("Substrate/Store/Source/Derived/Kind.rs"),

				Declare_File("Substrate/Store/Source/Derived/Codec.rs"),

				Declare_File("Substrate/Store/Source/Derived/Schema/All.rs"),

				Declare_File("Substrate/Tabular/Source/Storage/Table/Derived/Declarations.rs"),

				Declare_File("Element/Maintain/GeneratorRegistry/Source"),
			),

			Run:crate::Validate::Check::Functionality_Registry::Run,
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
