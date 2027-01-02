//! # Registry::Derivation::Gates: every Gate::Derivation outcome in harness order
//!
//! ## Contract
//!
//! - `Fn()`: the ordered `Gate::Derivation` rows with their runner pointers,
//!   VerificationMatrix anchors and declared inputs.
//!
//! ## Limits
//!
//! - Metadata only; the gate runners stay in their modules.

/// Every `Gate::Derivation` outcome in harness order.
pub fn Fn() -> &'static [Gate::Struct] {
	static CELL: std::sync::OnceLock<Vec<Gate::Struct>> =
		std::sync::OnceLock::new();

	CELL
		.get_or_init(|| {
			vec![
		Gate::Struct {
			Name: "FeatureMatrixCheck",

			Description: "FeatureMatrix::Derive::Fn succeeds and every structural invariant holds",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source: super::Gate_Inputs::GATE_SOURCE,

			Unit_Tests: const {
				&[
					Anchor::Test::Fn(
						"Element/Maintain/Test/FeatureMatrix.rs",
						"matrix_derives_all_profiles_features_capabilities_and_knowledge",
					),
					Anchor::Test::Fn(
						"Element/Maintain/Test/Derivation/Machine.rs",
						"FeatureMatrix_Provenance_Equals_Rendered_Canonical_Certificate",
					),
				]
			},

			Vitest_Tests: &[],

			Negative_Controls: const {
				&[Anchor::Unit_Control::Fn(
					"Element/Maintain/Test/FeatureMatrix.rs#feature_matrix_validate_rejects_tampered_capability_and_missing_feature",
				)]
			},

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("FeatureMatrixCheck"),

			Run: crate::Gate::Derivation::Feature_Matrix_Check,
		},
		Gate::Struct {
			Name: "FeatureCoreCheck",

			Description: "FeatureCore::Validate::Check reports no non-Ok invariant",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source: super::Gate_Inputs::GATE_SOURCE,

			Unit_Tests: const {
				&[
					Anchor::Test::Fn(
						"Element/Maintain/Test/FeatureRouting.rs",
						"composes_unified_core_for_every_profile",
					),
					Anchor::Test::Fn(
						"Element/Maintain/Test/Derivation/Machine.rs",
						"Catalog_Registers_All_Domains_And_Is_Valid",
					),
				]
			},

			Vitest_Tests: &[],

			Negative_Controls: &[],

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("FeatureCoreCheck"),

			Run: crate::Gate::Derivation::Feature_Core_Check,
		},
		Gate::Struct {
			Name: "FeatureCoverageCheck",

			Description: "FeatureCoverage::Validate::Check reports no non-Ok exhaustiveness invariant",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source: super::Gate_Inputs::GATE_SOURCE,

			Unit_Tests: &[],

			Vitest_Tests: &[],

			Negative_Controls: &[],

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("FeatureCoverageCheck"),

			Run: crate::Gate::Derivation::Feature_Coverage_Check,
		},
		Gate::Struct {
			Name: "ConformanceGate",

			Description: "Reactor conformance rows consistency and fresh canonical certificate",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source: super::Gate_Inputs::GATE_SOURCE,

			Unit_Tests: const {
				&[
					Anchor::Test::Fn(
						"Element/Maintain/Test/Derivation/Machine.rs",
						"Conformance_Committed_Certificate_Equals_Derived_Outcome",
					),
					Anchor::Test::Fn(
						"Element/Maintain/Test/Derivation/Machine.rs",
						"Conformance_Domain_Attests_Manifest_And_Reuses",
					),
				]
			},

			Vitest_Tests: &[],

			Negative_Controls: const {
				&[Anchor::Unit_Control::Fn(
					"Element/Maintain/Test/Derivation/Machine.rs#Conformance_Rejects_Inconsistent_Manifest_In_Scratch",
				)]
			},

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("ConformanceGate"),

			Run: crate::Gate::Derivation::Conformance_Gate,
		},
		Gate::Struct {
			Name: "FeatureConformanceGate",

			Description: "Feature x strategy x flavor conformance matrix invariants and freshness",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source: super::Gate_Inputs::GATE_SOURCE,

			Unit_Tests: const {
				&[
					Anchor::Test::Fn(
						"Element/Maintain/Test/FeatureConformance.rs",
						"conformance_gate_passes_on_the_repository",
					),
					Anchor::Test::Fn(
						"Element/Maintain/Test/FeatureConformance.rs",
						"conformance_matrix_is_green_for_all_profiles_plans_and_flavors",
					),
				]
			},

			Vitest_Tests: &[],

			Negative_Controls: &[],

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("FeatureConformanceGate"),

			Run: crate::Gate::Derivation::Feature_Conformance_Gate,
		},
		Gate::Struct {
			Name: "ReactorDescriptorsCheck",

			Description: "ReactorCommands/ReactorDomainCommands descriptor metadata and ReactorSchema canonical projection derivation report no Problems",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source: super::Gate_Inputs::GATE_SOURCE,

			Unit_Tests: const {
				&[Anchor::Test::Fn(
					"Element/Maintain/Test/Derivation/Machine.rs",
					"Reactor_Descriptors_Derive_Canonical_Metadata_And_All_Checks_Pass",
				)]
			},

			Vitest_Tests: &[],

			Negative_Controls: &[],

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("ReactorDescriptorsCheck"),

			Run: crate::Gate::Derivation::Reactor_Descriptors_Check,
		},
		Gate::Struct {
			Name: "TestBuildContractCheck",

			Description: "Static upstream test-build contract derivation reports no Problems",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source: super::Gate_Inputs::GATE_SOURCE,

			Unit_Tests: const {
				&[Anchor::Test::Fn(
					"Element/Maintain/Test/Derivation/TestBuildContract.rs",
					"TestBuildContract_Derives_Real_Contract_And_Reuses",
				)]
			},

			Vitest_Tests: &[],

			Negative_Controls: const {
				&[Anchor::Unit_Control::Fn(
					"Element/Maintain/Test/Derivation/TestBuildContract.rs#TestBuildContract_Rejects_Drifted_Scratch_Tree",
				)]
			},

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("TestBuildContractCheck"),

			Run: crate::Gate::Derivation::Test_Build_Contract_Check,
		},
		Gate::Struct {
			Name: "LanguageAssociationsGate",

			Description: "Language-association tables and canonical certificate are fresh and valid",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source: super::Gate_Inputs::GATE_SOURCE,

			Unit_Tests: const {
				&[
					Anchor::Test::Fn(
						"Element/Maintain/Test/Derivation/Machine.rs",
						"Catalog_Registers_All_Domains_And_Is_Valid",
					),
					Anchor::Test::Fn(
						"Element/Maintain/Test/Provenance/Manifest/ManifestCoversEveryLedgerRow.rs",
						"ManifestCoversEveryLedgerRow",
					),
				]
			},

			Vitest_Tests: &[],

			Negative_Controls: &[],

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("LanguageAssociationsGate"),

			Run: crate::LanguageAssociations::Gate::Check,
		},
		Gate::Struct {
			Name: "AssetTablesGate",

			Description: "Static asset MIME rows and localized theme tables are fresh and valid",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source: super::Gate_Inputs::GATE_SOURCE,

			Unit_Tests: const {
				&[
					Anchor::Test::Fn(
						"Element/Maintain/Test/Derivation/Machine.rs",
						"Catalog_Registers_All_Domains_And_Is_Valid",
					),
					Anchor::Test::Fn(
						"Element/Maintain/Test/Provenance/Manifest/ManifestCoversEveryLedgerRow.rs",
						"ManifestCoversEveryLedgerRow",
					),
				]
			},

			Vitest_Tests: &[],

			Negative_Controls: &[],

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("AssetTablesGate"),

			Run: crate::AssetTables::Gate::Check,
		},
		Gate::Struct {
			Name: "CommandWireCheck",

			Description: "Typed command-wire module and certificate are fresh and valid",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source: super::Gate_Inputs::GATE_SOURCE,

			Unit_Tests: const {
				&[Anchor::Test::Fn(
					"Element/Maintain/Test/CommandWire.rs",
					"Domain_Derives_Typed_Command_Wire_Tables_And_Certificate",
				)]
			},

			Vitest_Tests: &[],

			Negative_Controls: const {
				&[Anchor::Unit_Control::Fn(
					"Element/Maintain/Test/CommandWire.rs#Facts_Parse_Variants_Refuses_Undocumented_Variant",
				)]
			},

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("CommandWireCheck"),

			Run: crate::CommandWire::Gate::Check,
		},
		Gate::Struct {
			Name: "DecisionPolicyCheck",

			Description: "Decision policy derivation and projections are fresh and valid",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source: super::Gate_Inputs::GATE_SOURCE,

			Unit_Tests: const {
				&[
					Anchor::Test::Fn(
						"Element/Maintain/Test/Derivation/Machine.rs",
						"Catalog_Registers_All_Domains_And_Is_Valid",
					),
					Anchor::Test::Fn(
						"Element/Maintain/Test/Provenance/Coverage/GateOnlyCoveragePolicyIsExplicitForDecisionPolicyStateAuthorityAndTestBuild.rs",
						"GateOnlyCoveragePolicyIsExplicitForDecisionPolicyStateAuthorityAndTestBuild",
					),
				]
			},

			Vitest_Tests: &[],

			Negative_Controls: &[],

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("DecisionPolicyCheck"),

			Run: ::DecisionPolicy::Gate::Check,
		},
		Gate::Struct {
			Name: "StateAuthorityCheck",

			Description: "Single-authority state matrix projection is fresh",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source: super::Gate_Inputs::GATE_SOURCE,

			Unit_Tests: const {
				&[
					Anchor::Test::Fn(
						"Element/Maintain/Test/Provenance/Coverage/GateOnlyCoveragePolicyIsExplicitForDecisionPolicyStateAuthorityAndTestBuild.rs",
						"GateOnlyCoveragePolicyIsExplicitForDecisionPolicyStateAuthorityAndTestBuild",
					),
					Anchor::Test::Fn(
						"Element/Maintain/Test/StageCache/StateAuthority/StateAuthorityPublishCachesHitAndExplainsChanges.rs",
						"StateAuthorityPublishCachesHitAndExplainsChanges",
					),
				]
			},

			Vitest_Tests: &[],

			Negative_Controls: &[],

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("StateAuthorityCheck"),

			Run: ::StateAuthority::Gate::Check::Fn,
		},
		Gate::Struct {
			Name: "BuildIntegralityCheck",

			Description: "The normal build graph reaches every registered producer, domain, gate and validator",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Ownership_Invariant,

			Source: "Element/Maintain/Configuration/Source/Build/Driver/Integrality.rs",

			Unit_Tests: const {
				&[
					Anchor::Test::Fn(
						"Element/Maintain/Test/Gate/Gate/Incremental.rs",
						"GateIncrementalCacheableDerivationGates",
					),
					Anchor::Test::Fn(
						"Element/Maintain/Test/Derivation/Registration.rs",
						"RegistryDrivesValidatorsGatesAndCLIVerbs",
					),
				]
			},

			Vitest_Tests: &[],

			Negative_Controls: &[],

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("BuildIntegralityCheck"),

			Run: crate::Build::Driver::Integrality::Fn,
		},
		Gate::Struct {
			Name: "OwnershipMapCheck",

			Description: "Ownership::Check::Fn: every generated artifact has an owner/producer and declared consumers; no internal JSON remains; generated/bundle/package/database/cache sizes stay within relative ratchets or explicit allowances",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Ownership_Invariant,

			Source: "Element/Maintain/Configuration/Source/Ownership/Check.rs",

			Unit_Tests: const {
				&[
					Anchor::Test::Fn(
						"Element/Maintain/Test/Validate/Validator/Ownership/ownership_flags_declared_checked_in_output_missing_on_disk.rs",
						"ownership_flags_declared_checked_in_output_missing_on_disk",
					),
					Anchor::Test::Fn(
						"Element/Maintain/Test/Gate/Gate/Incremental.rs",
						"GateIncrementalCacheableDerivationGates",
					),
				]
			},

			Vitest_Tests: &[],

			Negative_Controls: &[],

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("OwnershipMapCheck"),

			Run: crate::Ownership::Check::Fn,
		},
		Gate::Struct {
			Name: "BuildOrderCheck",

			Description: "Build::Order::Fn: producer/stage dependencies are acyclic and no new unowned generated input remains",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Ownership_Invariant,

			Source: "Element/Maintain/Configuration/Source/Build/Order.rs",

			Unit_Tests: const {
				&[
					Anchor::Test::Fn(
						"Element/Maintain/Test/Derivation/Registration.rs",
						"RegistryDrivesValidatorsGatesAndCLIVerbs",
					),
					Anchor::Test::Fn(
						"Element/Maintain/Test/Gate/Gate/Incremental.rs",
						"GateIncrementalCacheableDerivationGates",
					),
				]
			},

			Vitest_Tests: &[],

			Negative_Controls: &[],

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("BuildOrderCheck"),

			Run: crate::Build::Order::Fn,
		},
		Gate::Struct {
			Name: "WorkspaceTopologyCheck",

			Description: "WorkspaceTopology::Check::Fn: package exports/dependencies, tsconfig paths, source aliases, Cargo members/workspace dependencies and crate edges match the topology projection",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Ownership_Invariant,

			Source: "Element/Maintain/WorkspaceTopology/Source/Check.rs",

			Unit_Tests: const {
				&[
					Anchor::Test::Fn(
						"Element/Maintain/Test/Validate/Validator/Ownership/workspace_topology_audit_flags_export_tsconfig_cargo_member_and_workspace_dependency_drift.rs",
						"workspace_topology_audit_flags_export_tsconfig_cargo_member_and_workspace_dependency_drift",
					),
					Anchor::Test::Fn(
						"Element/Maintain/Test/Derivation/Registration.rs",
						"RegistryDrivesValidatorsGatesAndCLIVerbs",
					),
				]
			},

			Vitest_Tests: &[],

			Negative_Controls: &[],

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("WorkspaceTopologyCheck"),

			Run: ::WorkspaceTopology::Check::Fn,
		},
		Gate::Struct {
			Name: "ValidationHarnessCheck",

			Description: "The whole Validate registry runs through Validate::Run_Gated and reports no Error rows",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source: super::Gate_Inputs::GATE_SOURCE,

			Unit_Tests: const {
				&[
					Anchor::Test::Fn(
						"Element/Maintain/Test/Derivation/Registration.rs",
						"RegistryDrivesValidatorsGatesAndCLIVerbs",
					),
					Anchor::Test::Fn(
						"Element/Maintain/Test/Gate/Gate/Incremental.rs",
						"GateIncrementalCacheableDerivationGates",
					),
				]
			},

			Vitest_Tests: &[],

			Negative_Controls: &[],

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("ValidationHarnessCheck"),

			Run: crate::Gate::Derivation::Validation_Harness_Check,
		},
		Gate::Struct {
			Name: "PerformanceBudgetCheck",

			Description: "Portable relative performance budgets: catalog invariants hold and recorded traces show no meaningful regression",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Ownership_Invariant,

			Source: "Element/Maintain/Configuration/Source/Performance/Gate.rs",

			Unit_Tests: const {
				&[
					Anchor::Test::Fn(
						"Element/Maintain/Test/Performance/Gate/Gate_Validates_Catalog_And_Fails_Only_On_Regression.rs",
						"Gate_Validates_Catalog_And_Fails_Only_On_Regression",
					),
					Anchor::Test::Fn(
						"Element/Maintain/Test/Derivation/Registration.rs",
						"RegistryDrivesValidatorsGatesAndCLIVerbs",
					),
				]
			},

			Vitest_Tests: &[],

			Negative_Controls: &[],

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("PerformanceBudgetCheck"),

			Run: crate::Performance::Gate::Check,
		},
		Gate::Struct {
			Name: "FunctionalityRegistryCheck",

			Description: "Functionality::Catalog/Validate/Measure and Claims::Validate_All: no duplicate IDs or claims, required fields and evidence anchors present, closed family/plane/primitive labels, Missing/Stub/FallbackOnly rows as explicit Placeholder Containers, unresolved anchors refused and Container single-unit measurement consistent; persisted FunctionalityRegistry Derived rows (Producer Maintain.Functionality, v2 canonical slots, codec round trip, catalog count, persisted-row equality) validate through Derivation::Functionality::Rows/Publish",

			Kind:
				::VerificationMatrix::Model::Invariant_Kind::Contract_Invariant,

			Source: super::Gate_Inputs::GATE_SOURCE,

			Unit_Tests: &[],

			Vitest_Tests: &[],

			Negative_Controls: &[],

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("FunctionalityRegistryCheck"),

			Run: crate::Validate::Check::Functionality_Registry::Gate,
		},
			]
		})
		.as_slice()
}


use super::{super::Anchor, Gate};
