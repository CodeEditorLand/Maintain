//! # Registry::Derivation::Gate_Inputs: inputs derived for every Gate::Derivation row
//!
//! ## Contract
//!
//! - `Fn(Name)`: declared inputs of one derivation gate in `Gates::Fn()` order:
//!   the fixed `Gate::Derivation` harness file, inputs projected from every
//!   `GeneratorRegistry` generator/derivation/extra-artifact row whose `Gate`
//!   names the gate, and only the gate-specific extras in this file.
//! - `GATE_SOURCE`: the one harness source path used by derivation gate rows.
//!
//! ## Limits
//!
//! - Metadata only; derived inputs never replace gate behavior and never scan
//!   the filesystem.

/// Harness source path for derivation gate rows.
pub(crate) const GATE_SOURCE: &str =
	::GeneratorRegistry::Input::Derived::Gate_Derivation_Source;

static NAMES: &[&'static str] = &[
	"FeatureMatrixCheck",
	"FeatureCoreCheck",
	"FeatureCoverageCheck",
	"ConformanceGate",
	"FeatureConformanceGate",
	"ReactorDescriptorsCheck",
	"TestBuildContractCheck",
	"LanguageAssociationsGate",
	"AssetTablesGate",
	"CommandWireCheck",
	"DecisionPolicyCheck",
	"StateAuthorityCheck",
	"BuildIntegralityCheck",
	"OwnershipMapCheck",
	"BuildOrderCheck",
	"WorkspaceTopologyCheck",
	"ValidationHarnessCheck",
	"PerformanceBudgetCheck",
	"FunctionalityRegistryCheck",
];

/// Declared inputs of one derivation gate by name.
pub(crate) fn Fn(Name: &str) -> &'static [Input_Declaration] {
	static CELL: std::sync::OnceLock<
		std::collections::BTreeMap<&'static str, Vec<Input_Declaration>>,
	> = std::sync::OnceLock::new();

	let Map = CELL.get_or_init(|| {
		let mut Map = std::collections::BTreeMap::new();

		for Name in NAMES {
			Map.insert(*Name, Build(Name));
		}

		Map
	});

	Map.get(Name).map(Vec::as_slice).unwrap_or(&[])
}

fn Build(Name: &'static str) -> Vec<Input_Declaration> {
	let mut Out: Vec<Input_Declaration> = Vec::new();

	Push(&mut Out, Declare_File(Derived::Gate_Derivation_Source));

	match Name {
		"FeatureMatrixCheck" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/FeatureMatrix.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Resolution/Profile_Descriptor"),
				Declare_File("Element/Common/Configuration/Source/Domain/Profile"),
				Declare_File("Element/Mountain/tauri.conf.json"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"FeatureCoreCheck" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/FeatureCore.rs"),
				Declare_File("Element/Common/Configuration/Source/Domain/Profile"),
				Declare_File("Element/Mountain/tauri.conf.json"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"FeatureCoverageCheck" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/FeatureCoverage/Source"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"ConformanceGate" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Mountain/Configuration/Source/IPC/ReactorConformance"),
				Declare_File("Substrate/Reactor/Source/Conformance"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"FeatureConformanceGate" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/FeatureConformance.rs"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"ReactorDescriptorsCheck" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Mountain/Configuration/Source/IPC/ReactorSchema"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"TestBuildContractCheck" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}
		},
		"LanguageAssociationsGate" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/LanguageAssociations.rs"),
				Declare_File("Element/Maintain/LanguageAssociations/Source"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"AssetTablesGate" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/AssetTables.rs"),
				Declare_File("Element/Maintain/AssetTables/Source"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"CommandWireCheck" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/CommandWire.rs"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"DecisionPolicyCheck" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/DecisionPolicy/Source/Library.rs"),
				Declare_Digest("Target/Knowledge.redb#DerivedDecisionPolicy"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"StateAuthorityCheck" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_Digest("Target/Knowledge.redb#DerivedStateAuthority"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"BuildIntegralityCheck" => {
			for Declaration in Derived::Registry_Base() {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/Gate.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Gate/Checks.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Gate/Incremental.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Driver/Integrality.rs"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"OwnershipMapCheck" => {
			for Declaration in Derived::Registry_Base() {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/Ownership"),
				Declare_File("Element/Maintain/Configuration/Source/Ownership.rs"),
				Declare_File("Element/Maintain/Configuration/Ownership/SizeBaseline.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Bundle_DCE.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Driver/CLI/Size"),
				Declare_File("Element/Maintain/WorkspaceTopology/Source"),
				Declare_File("Substrate/Hosted/Source/Cache/Shared.rs"),
				Declare_File("Substrate/Hosted/Source/Stage/Budget.rs"),
				Declare_Owner("Maintain"),
				Declare_Owner("Exchange"),
				Declare_Owner("Common"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"BuildOrderCheck" => {
			for Declaration in Derived::Registry_Base() {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/Build/Order.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Order"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"WorkspaceTopologyCheck" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}
		},
		"ValidationHarnessCheck" => {
			for Declaration in Derived::Registry_Base() {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/Validate"),
				Declare_File("Element/Maintain/ValidateModel/Source"),
				Declare_File("Element/Maintain/Configuration/Source/Validate.rs"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"PerformanceBudgetCheck" => {
			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/Performance.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Performance"),
				Declare_File("Element/Maintain/PerformanceDocumentation/Source"),
				Declare_File("Element/Maintain/PerformanceCore/Source"),
				Declare_File("Substrate/Hosted/Source/Stage.rs"),
				Declare_File("Substrate/Hosted/Source/Stage/Budget.rs"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"FunctionalityRegistryCheck" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Functionality_Registry.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Functionality.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Functionality/Claims.rs"),
				Declare_File("Substrate/Carrier/Source/FunctionalityModel.rs"),
				Declare_File("Substrate/Carrier/Source/ContractModel.rs"),
				Declare_File("Substrate/Carrier/Source/PlaceholderModel.rs"),
				Declare_File("Element/Common/Configuration/Source/Notice.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
				Declare_File("Element/Maintain/Configuration/Source/Gate/Checks.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Derivation/Functionality/Projection.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Derivation/Catalog.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Driver/Integrality.rs"),
				Declare_File("Substrate/Store/Source/Derived/Kind.rs"),
				Declare_File("Substrate/Store/Source/Derived/Codec.rs"),
				Declare_File("Substrate/Store/Source/Derived/Schema/All.rs"),
				Declare_File("Substrate/Tabular/Source/Storage/Table/Derived/Declarations.rs"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		_ => {},
	}

	Out
}

fn Push_Extra(Out: &mut Vec<Input_Declaration>, Extra: &'static str) {
	if let Some(Value) = Extra.strip_prefix("Owner:") {
		Push(Out, Declare_Owner(Value));
	} else if let Some(Value) = Extra.strip_prefix("Digest:") {
		Push(Out, Declare_Digest(Value));
	} else if let Some(Value) = Extra.strip_prefix("File:") {
		Push(Out, Declare_File(Value));
	} else {
		Push(Out, Derived::From_Path(Extra));
	}
}

use ::GeneratorRegistry::Input::Declare_Digest::Fn as Declare_Digest;
use ::GeneratorRegistry::Input::Declare_File::Fn as Declare_File;
use ::GeneratorRegistry::Input::Declare_Owner::Fn as Declare_Owner;
use ::GeneratorRegistry::Input::Derived;
use ::GeneratorRegistry::Input::Input_Declaration::Struct as Input_Declaration;
