//! # VerificationMatrix::Gate_Inputs: inputs derived for named Gate::Fn checks
//!
//! ## Contract
//!
//! - `Fn()`: the named gate input rows in matrix order; every row derives its
//!   generator/derivation/artifact inputs from the `GeneratorRegistry` rows whose
//!   `Gate` names it, the fixed `Gate::Checks` harness and shared
//!   `Registry_Base`/`Profile_Base` fragments, plus only the check-specific
//!   extras listed here.
//! - `Registry::Gate_Inputs()` delegates to this owner; `Gate::Checks::Inputs`
//!   resolves named gates through it.
//!
//! ## Limits
//!
//! - Metadata only; derived inputs never scan the filesystem and never replace
//!   check behavior.

/// Named gate input rows owned by the verification matrix.
pub fn Fn() -> &'static [Gate_Input] {
	static CELL: std::sync::OnceLock<Vec<Gate_Input>> = std::sync::OnceLock::new();

	CELL
		.get_or_init(|| {
			vec![
				Gate_Input {
					Name: "CodegenCheck",

					Inputs: Inputs("CodegenCheck"),
				},
				Gate_Input {
					Name: "DTOParity",

					Inputs: Inputs("DTOParity"),
				},
				Gate_Input {
					Name: "TemplateCheck",

					Inputs: Inputs("TemplateCheck"),
				},
				Gate_Input {
					Name: "ProfileMatrixCheck",

					Inputs: Inputs("ProfileMatrixCheck"),
				},
				Gate_Input {
					Name: "BuildEnvReadCheck",

					Inputs: Inputs("BuildEnvReadCheck"),
				},
				Gate_Input {
					Name: "ContributionGraphCheck",

					Inputs: Inputs("ContributionGraphCheck"),
				},
				Gate_Input {
					Name: "ImplementationStateCheck",

					Inputs: Inputs("ImplementationStateCheck"),
				},
				Gate_Input {
					Name: "MountainSourceGeneratedCheck",

					Inputs: Inputs("MountainSourceGeneratedCheck"),
				},
				Gate_Input {
					Name: "TrackModelCheck",

					Inputs: Inputs("TrackModelCheck"),
				},
				Gate_Input {
					Name: "VerificationMatrixCheck",

					Inputs: Inputs("VerificationMatrixCheck"),
				},
				Gate_Input {
					Name: "VariantCoverageCheck",

					Inputs: Inputs("VariantCoverageCheck"),
				},
			]
		})
		.as_slice()
}

fn Inputs(Name: &'static str) -> &'static [Input_Declaration] {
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

static NAMES: &[&'static str] = &[
	"CodegenCheck",
	"DTOParity",
	"TemplateCheck",
	"ProfileMatrixCheck",
	"BuildEnvReadCheck",
	"ContributionGraphCheck",
	"ImplementationStateCheck",
	"MountainSourceGeneratedCheck",
	"TrackModelCheck",
	"VerificationMatrixCheck",
	"VariantCoverageCheck",
];

fn Build(Name: &'static str) -> Vec<Input_Declaration> {
	let mut Out: Vec<Input_Declaration> = Vec::new();

	Push(&mut Out, Declare_File(Derived::Gate_Checks_Source));

	match Name {
		"CodegenCheck" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/Gate/Check/Surface/Codegen_Check.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Codegen"),
				Declare_File("Element/Maintain/CodegenOutput/Source"),
				Declare_File("Element/Maintain/CodegenContract/Source"),
				Declare_File("Element/Maintain/CodegenDTO/Source"),
				Declare_File("Element/Maintain/CodegenDTOModel/Source"),
				Declare_File("Element/Maintain/FeatureCore/Source"),
				Declare_File("Element/Maintain/Knowledge/Source"),
				Declare_Owner("Maintain"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"DTOParity" => {
			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/Gate/Check/State/DTO_Parity.rs"),
				Declare_File("Element/Maintain/CodegenDTO/Source/Generator/DTO.rs"),
				Declare_File("Element/Maintain/DeriveDTO/Source/DTO"),
				Declare_File("Element/Mountain/Configuration/Source"),
				Declare_File("Element/Common/Configuration/Source/Contract"),
				Declare_File("Element/Sky/Source/Generated/DTO"),
				Declare_File("Element/Common/Configuration/Source/Generated/Contract"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"TemplateCheck" => {
			for Declaration in Derived::Gate_Inputs(Name, true) {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/Gate/Check/Surface/Template_Check.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Template.rs"),
				Declare_File("Element/Maintain/Format/Source/Exclusion"),
				Declare_File("Element/Maintain/Format/Source/Exclusion.rs"),
				Declare_File("turbo.json"),
				Declare_File("Element/Maintain/Configuration/Source/Registry.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
				Declare_File("Element/Maintain/GeneratorRegistry/Source"),
				Declare_File("Element/Maintain/Configuration/Source/Configuration"),
				Declare_File("Element/Maintain/Configuration/Source/Configuration.rs"),
				Declare_File("Element/Maintain/ConfigurationCore/Source"),
				Declare_File("Element/Maintain/ConfigurationCore/Cargo.toml"),
				Declare_File("Cargo.toml"),
				Declare_File("Element/*/Cargo.toml"),
				Declare_File(".config/land/generated"),
				Declare_File("Element/*/.npmrc"),
				Declare_File("Element/*/tsconfig.check.json"),
				Declare_File("Element/*/README.md"),
				Declare_File("Element/*/Source/Template.rs"),
				Declare_File("Element/*/Template.rs"),
				Declare_File("Element/Mountain/*.svg"),
				Declare_File("Element/Mountain/tauri.conf.prod.json"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"ProfileMatrixCheck" => {
			for Declaration in Derived::Profile_Base() {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/Gate/Check/Surface/Profile_Matrix_Check.rs"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"BuildEnvReadCheck" => {
			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/Gate/Check/Surface/Build_Environment_Read_Check.rs"),
				Declare_File("Element"),
				Declare_File("Substrate"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"ContributionGraphCheck" => {
			for Declaration in Derived::Gate_Inputs(Name, false) {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/Gate/Check/Surface/Contribution_Graph_Check.rs"),
				Declare_File("Element/Maintain/Configuration/Source/ContributionGraph.rs"),
				Declare_File("Element/Maintain/ContributionGraph/Source"),
				Declare_Digest("Target/Knowledge.redb#DerivedContributionGraphReport"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"ImplementationStateCheck" => {
			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/Gate/Check/Surface/Implementation_State_Check.rs"),
				Declare_File("Element/Maintain/Implementation/Source/Library.rs"),
				Declare_File("Element/Maintain/Implementation/Source/Implementation"),
				Declare_Digest("Target/Knowledge.redb#DerivedImplementationState"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"MountainSourceGeneratedCheck" => {
			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/Gate/Check/Surface/Mountain_Source_Generated_Check.rs"),
				Declare_File("Element/Mountain/Configuration/Generated/Rest"),
				Declare_File("Element/Mountain/Configuration/Source"),
				Declare_File("Element/Rest/Configuration/Source/Fact"),
				Declare_Digest("Target/Knowledge.redb#Upstream.FactSnapshot"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"TrackModelCheck" => {
			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/Gate/Check/Surface/Track_Model_Check.rs"),
				Declare_File("Element/Mountain/Configuration/Generated/Rest/TrackModel.rs"),
				Declare_File("Element/Mountain/Lower"),
				Declare_File("Element/Mountain/Configuration/Source"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"VerificationMatrixCheck" => {
			for Declaration in Derived::Registry_Base() {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/Gate.rs"),
				Declare_File("Element/Maintain/Configuration/Source/VerificationMatrix"),
				Declare_File("Element/Maintain/Configuration/Source/VerificationMatrix.rs"),
				Declare_File("Element/Maintain/VerificationMatrix/Source"),
				Declare_File("Element/Maintain/Scenario/Source"),
			] {
				Push_Extra(&mut Out, Extra);
			}
		},
		"VariantCoverageCheck" => {
			for Declaration in Derived::Profile_Base() {
				Push(&mut Out, Declaration);
			}

			for Extra in [
				Declare_File("Element/Maintain/Configuration/Source/Gate/Check/Surface/Variant_Coverage_Check.rs"),
				Declare_File("Element/Maintain/Configuration/Source/FeatureCore"),
				Declare_File("Element/Maintain/Configuration/Source/FeatureCore.rs"),
				Declare_File("Element/Maintain/FeatureCore/Source"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Resolution/Route"),
				Declare_File("Element/Maintain/Configuration/Source/Template"),
				Declare_File("Element/Maintain/DeriveTransport/Source"),
				Declare_File("Element/Common/Configuration/Source/Surface"),
				Declare_File("Element/Common/Configuration/Source/Surface.rs"),
				Declare_File(".config/land/profiles.toml"),
				Declare_File("Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts"),
				Declare_Digest("Target/Knowledge.redb#DerivedMainThreadProtocol"),
				Declare_Digest("Target/Knowledge.redb#DerivedSurface"),
				Declare_Digest("Target/Knowledge.redb#DerivedFeatureGraph"),
				Declare_Digest("Target/Knowledge.redb#Upstream.VSCodeProtocol"),
				Declare_Digest("Target/Knowledge.redb#Upstream.VSCodeDTSSurface"),
				Declare_Digest("Target/Knowledge.redb#Upstream.VSCodeSchema"),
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

use crate::Model::Gate_Input;
