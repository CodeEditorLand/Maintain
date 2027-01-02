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

			Vitest_Tests: &[],

			Negative_Controls: &[],

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("BuildOrderCheck"),

			Run: crate::Gate::Derivation::Build_Order_Check,
		},

			Vitest_Tests: &[],

			Negative_Controls: &[],

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("WorkspaceTopologyCheck"),

			Run: ::WorkspaceTopology::Check::Fn,
		},

			Vitest_Tests: &[],

			Negative_Controls: &[],

			Needs_Root: true,

			Inputs: super::Gate_Inputs::Fn("PerformanceBudgetCheck"),

			Run: crate::Performance::Gate::Check,
		},
			]
		})
		.as_slice()
}

use super::{super::Anchor, Gate};
