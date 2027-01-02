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
	"FeatureConformanceGate",
	"ReactorDescriptorsCheck",
	"LanguageAssociationsGate",
	"AssetTablesGate",
	"CommandWireCheck",
	"DecisionPolicyCheck",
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
				Push(&mut Out, Extra);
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
				Push(&mut Out, Extra);
			}
		},

		"FeatureConformanceGate" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/FeatureConformance.rs"),
			] {
				Push(&mut Out, Extra);
			}
		},
		"ReactorDescriptorsCheck" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Mountain/Configuration/Source/IPC/ReactorSchema"),
			] {
				Push(&mut Out, Extra);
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
				Push(&mut Out, Extra);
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
				Push(&mut Out, Extra);
			}
		},
		"CommandWireCheck" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/CommandWire.rs"),
			] {
				Push(&mut Out, Extra);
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
				Push(&mut Out, Extra);
			}
		},


		_ => {},
	}

	Out
}


use ::GeneratorRegistry::Input::Declare_Digest::Fn as Declare_Digest;
use ::GeneratorRegistry::Input::Declare_File::Fn as Declare_File;
use ::GeneratorRegistry::Input::Declare_Owner::Fn as Declare_Owner;
use ::GeneratorRegistry::Input::Derived::{self, Push};
use ::GeneratorRegistry::Input::Input_Declaration::Struct as Input_Declaration;
