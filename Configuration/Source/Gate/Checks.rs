//! # Gate::Checks: the typed bounded checks of `Gate::Fn`
//!
//! ## Contract
//!
//! - `All() -> &'static [Check]`: every `Gate::Fn` shared-model check in
//!   execution order, one row per check (`Name`, `Description`, `Needs_Root`,
//!   `Inputs`, `Cache`, `Run`). `Gate::Fn` iterates these rows and appends
//!   `Registry::Derivation::Gates::Fn()`.
//! - `Inputs(Name) -> &'static [Input_Declaration]`: the declared inputs of one
//!   check. Named gates already declared in
//!   `VerificationMatrix::Registry::Gate_Inputs()` resolve through that one
//!   owner; every other row carries its own declarations here, and the
//!   `inputs!` macro prepends the single shared Gate/Checks harness input from
//!   `GeneratorRegistry::Input::Derived::Gate_Checks_Source`. No input list is
//!   duplicated; `inputs!` accepts literal or `'static` const paths.
//! - `Find(Name)`: look one check row up by name.
//! - `Cache`: whether the check has a complete declared input/output contract
//!   and is worth caching. `CodegenCheck` folds the generator freshness checks
//!   (codegen, template projections, Services parity, Mountain generated Rest
//!   and TrackModel) under one cached row with complete declared inputs;
//!   `KnowledgeDCECheck` and other file-based checks declare complete inputs and
//!   are `Cache: true`. `ProfileMatrixCheck` and checks with a broad read stay `Cache: false`;
//!   `ShardProvenanceCheck` also stays `Cache: false` because it verifies the
//!   whole store through `Provenance::Shard::All_Problems` and records its
//!   per-shard pass outcomes through `Provenance::Shard::Verify`.
//! - `MUST NOT` weaken a check: every row calls the same existing owner
//!   (`Gate::Check::*`, `Gate::Generation::Check::*`) with the same result as
//!   the former inline list.
//! - `MUST NOT` write: every runner is a read-only check.
//!
//! ## Limits
//!
//! - Pure in-memory model checks read compiled crate behavior; their `Inputs`
//!   name the model crate sources for selection, but they are `Cache: false`
//!   because their cost is negligible and compiled behavior is not a file
//!   digest.
//! - Derivation gates are not rows here; `Registry::Derivation::Gates::Fn` owns
//!   them and `Gate::Incremental` runs them after these rows in registry order.

/// One bounded `Gate::Fn` check.
#[derive(Clone, Copy)]
pub struct Check {
	/// Gate outcome name (unchanged from `Gate::Fn`).
	pub Name: &'static str,

	/// Short check description.
	pub Description: &'static str,

	/// Whether the runner needs the resolved Land root.
	pub Needs_Root: bool,

	/// Declared inputs for selection and cache identity; empty when the named
	/// gate's inputs are owned by `VerificationMatrix::Registry::Gate_Inputs`.
	pub Inputs: &'static [Input_Declaration],

	/// Whether a pass outcome can be cached by declared digests.
	pub Cache: bool,

	/// The check runner.
	pub Run: fn(&std::path::Path) -> Result<(), String>,
}

/// Validates one bounded gate check row: name and description are required and
/// the runner is present.
pub fn Validate_Check(Body: &Check) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("gate-check: name must not be empty"));
	}

	if Body.Description.trim().is_empty() {
		return Err(format!(
			"gate-check `{}`: description must not be empty",
			Body.Name
		));
	}

	Ok(())
}

// Canonical GateCheck Container kind (`Body = Gate::Checks::Check`).
Common::Define_Notice_Kind!(
	GateCheckKind,
	"GateCheck",
	Check,
	Columns = ["Name", "Description", "Needs_Root", "Inputs", "Cache"],
	Validate = Validate_Check
);

/// Canonical GateCheck Container row: one bounded `Gate::Fn` check as
/// `Container<GateCheckKind>`.
pub type GateCheck = Common::Notice::Row<GateCheckKind>;

impl Check {
	/// Wraps this check row as one canonical GateCheck Container row.
	pub fn As_Container(&self) -> GateCheck {
		GateCheck::From_Body(self.Name.to_string(), *self)
	}
}

/// Every bounded check as canonical GateCheck Container rows in execution
/// order.
pub fn All_Containers() -> Vec<GateCheck> {
	All().iter().map(Check::As_Container).collect()
}

macro_rules! inputs {

	($($Path:expr),* $(,)?) => {
		{
			const Declared:&'static [Input_Declaration] = &[
				Declare_File(::GeneratorRegistry::Input::Derived::Gate_Checks_Source),
				$(Declare_File($Path)),*
			];

			Declared
		}
	};
}

macro_rules! rootless {
	($Name:ident, $Path:path) => {
		fn $Name(_Root: &std::path::Path) -> Result<(), String> { $Path() }
	};
}

rootless!(Run_Codegen_Check, crate::Gate::Check::Surface::Internal::Codegen_Check::Fn);

rootless!(
	Run_TypeScript_Validity,
	crate::Gate::Generation::Check::TypeScript_Validity_Check::Fn
);

rootless!(
	Run_Profile_Matrix_Check,
	crate::Gate::Check::Surface::Internal::Profile_Matrix_Check::Fn
);

rootless!(
	Run_Variant_Coverage_Check,
	crate::Gate::Check::Surface::Internal::Variant_Coverage_Check::Fn
);

fn Run_Knowledge_DCE_Check(_Root: &std::path::Path) -> Result<(), String> {
	crate::Gate::Check::Surface::Internal::Knowledge_DCE_Services_Check::Fn()?;

	crate::Gate::Check::Surface::Internal::Knowledge_DCE_Profile_Check::Fn()?;

	crate::Gate::Check::Surface::Internal::Knowledge_DCE_Route_Check::Fn()
}


fn Run_Shard_Provenance_Check(Root: &std::path::Path) -> Result<(), String> {
	let Problems = crate::Provenance::Shard::All_Problems(Root, true)
		.map_err(|Why| format!("shard provenance: {Why}"))?;

	if Problems.is_empty() {
		return Ok(());
	}

	let Shown: Vec<String> = Problems
		.iter()
		.take(8)
		.map(|Each| {
			let Shard = match Each.Shard.is_empty() {
				true => "Partition",

				false => Each.Shard.as_str(),
			};

			let Family = match Each.Family.is_empty() {
				true => String::new(),

				false => format!("#{}", Each.Family),
			};

			format!("{Shard}{Family}: {}", Each.Reason)
		})
		.collect();

	Err(format!(
		"shard provenance: {} problem(s): {}",
		Problems.len(),
		Shown.join("; ")
	))
}

fn Run_Structural_Integrity_Check(
	Root: &std::path::Path,
) -> Result<(), String> {
	::Format::Integrity::Scan::Files::Fn(Root)
}

/// Every bounded `Gate::Fn` check in execution order.
pub fn All() -> &'static [Check] {
	static ROWS: std::sync::OnceLock<Vec<Check>> = std::sync::OnceLock::new();

	ROWS
		.get_or_init(|| {
			vec![
		Check {
			Name:"CodegenCheck",

			Description:"Maintain Codegen --Check for every generator (R19)",

			Needs_Root:false,

			Inputs:&[],

			Cache:true,

			Run:Run_Codegen_Check,
		},
		Check {
			Name:"TypeScriptValidity",

			Description:"Every generated TypeScript output type-checks through tsrs",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Generation.rs",

				"Element/Maintain/Configuration/Source/Gate/Generation/Check/TypeScript_Validity_Check.rs",

				"Element/Maintain/Configuration/Source/Gate/Generation/At/TypeScript_Validity_Check_At.rs",

				"Element/Maintain/Configuration/Source/Registry.rs",

				"Element/Maintain/GeneratorRegistry/Source",

				"Element/Maintain/Generator/Source/TypeCheck.rs",

				"Element/Maintain/Configuration/Source/Registry",

				Common::Profile::Layout::Build::GeneratedDirectory::Const,

				"Element/Common/Configuration/Source/Generated",

				"Element/Common/TypeScript/Generated",

				"Element/Mountain/Configuration/Generated",

				"Element/Sky/Source/Generated",

				"Element/Wind/Source/IPC/Generated",

				"Element/Wind/Source/Service/Generated",

				"Element/Wind/Source/Service/TauriMainProcessService/Tier/Generated",

				"Element/Wind/Source/Transport/Generated",

				"Element/Wind/Source/Types/Rest/Generated",

				"Element/Cocoon/Source/Protocol/Generated",

				"Element/Maintain/Configuration/Generated",

				"Element/Rest/Configuration/Generated",

				"Element/Rest/Generated",

				"Element/Sky/Source/Function/Generated",

				"Element/Vine/Configuration/Generated",
			),

			Cache:true,

			Run:Run_TypeScript_Validity,
		},
		Check {
			Name:"KnowledgeDCECheck",

			Description:"KnowledgeDCE Services, Profile and Route checks agree",

			Needs_Root:false,

			Inputs:{
				const Declared:&'static [Input_Declaration] = &[
					Declare_File(::GeneratorRegistry::Input::Derived::Gate_Checks_Source),
					Declare_File("Element/Maintain/Configuration/Source/Gate/Check/Surface/Knowledge_DCE_Services_Check.rs"),
					Declare_File("Element/Maintain/Configuration/Source/KnowledgeDCE"),
					Declare_File("Element/Maintain/Generator/Source/KnowledgeDCE"),
					Declare_File("Element/Rest/Configuration/Source/Disable/Witness.rs"),
					Declare_File("Element/Rest/Configuration/Source/Disable/Retained.rs"),
					Declare_File("Element/Rest/Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts"),
					Declare_File("Element/Rest/Configuration/Source/Rewrite/Polyfill"),
					Declare_File("Element/Maintain/ServiceGraph/Source"),
					Declare_File("Element/Maintain/ServiceGraph/Source/Library.rs"),
					Declare_File("Dependency/Microsoft/Dependency/Editor/src"),
					Declare_File("Element/Sky/Source"),
					Declare_File("Element/Wind/Source"),
					Declare_File("Element/Mountain/Configuration/Source"),
					Declare_Digest("Target/Knowledge.redb#Contract.Service"),
					Declare_Digest("Target/Knowledge.redb#Projection.Consumer"),
					Declare_File("Element/Maintain/Configuration/Source/Gate/Check/Surface/Knowledge_DCE_Profile_Check.rs"),
					Declare_File(".config/land/generated/knowledge-dce"),
					Declare_File(".config/land/generated/profiles"),
					Declare_File("Element/Rest/Generated/Fact"),
					Declare_File("Target/Knowledge.redb"),
					Declare_File("Element/Mountain/Cargo.toml"),
					Declare_File("Element/Mountain/tauri.conf.json"),
					Declare_File("Element/Common/Configuration/Source/Domain/Profile"),
					Declare_File("Element/Maintain/Configuration/Source/Gate/Check/Surface/Knowledge_DCE_Route_Check.rs"),
					Declare_File("Element/Wind/Source/Service/TauriMainProcessService/Tier/Generated/RouteDispatch.ts"),
					Declare_File("Element/Wind/Source/Utility/Tier.ts"),
					Declare_File("Element/Wind/Source/IPC/ChannelRouteMap.ts"),
					Declare_File("Element/Wind/Source/IPC/Channel.Table.ts"),
					Declare_File("Element/Wind/Source/Service/TauriMainProcessService/Tier/_IsMountainOwnedRoute.ts"),
					Declare_File("Element/Wind/Source/Shim/Type/ShimLevel.ts"),
					Declare_File("Element/Wind/Source/Configuration/Route/Value/Overlays.ts"),
					Declare_File("Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs"),
				];

				Declared
			},

			Cache:true,

			Run:Run_Knowledge_DCE_Check,
		},
		Check {
			Name:"ProfileMatrixCheck",

			Description:"Generated profile descriptors satisfy every build invariant",

			Needs_Root:false,

			Inputs:&[],

			Cache:false,

			Run:Run_Profile_Matrix_Check,
		},
		Check {
			Name:"VariantCoverageCheck",

			Description:"Every build variant/profile keeps full canonical SurfaceDescriptor coverage",

			Needs_Root:false,

			Inputs:&[],

			Cache:false,

			Run:Run_Variant_Coverage_Check,
		},
		Check {
			Name:"ShardProvenanceCheck",

			Description:"Per-shard Store::Shard Merkle roots, manifests and digests verify clean",

			Needs_Root:true,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Provenance/Shard.rs",

				"Element/Maintain/Configuration/Source/Provenance.rs",

				"Substrate/Store/Source/Shard",

				"Substrate/Store/Source/Shard.rs",

				"Substrate/Store/Source/Foundation/Family",

				"Substrate/Store/Source/Foundation/Family.rs",
			),

			Cache:false,

			Run:Run_Shard_Provenance_Check,
		},
		Check {
			Name:"StructuralIntegrityCheck",

			Description:"Every first-party Rust/TypeScript/JavaScript source parses and has no truncated or appended-closing-token tail",

			Needs_Root:true,

			Inputs:inputs!(
				"Element/Maintain/Format/Source/Integrity.rs",

				"Element/Maintain/Format/Source/Integrity",

				"Element/Maintain/Format/Cargo.toml",

				"Element",

				"Substrate",
			),

			Cache:false,

			Run:Run_Structural_Integrity_Check,
		},
			]
		})
		.as_slice()
}

/// Look one bounded check up by name.
pub fn Find(Name: &str) -> Option<&'static Check> {
	All().iter().find(|Each| Each.Name == Name)
}

/// The declared inputs of one check; named gates owned by
/// `VerificationMatrix::Registry::Gate_Inputs` resolve through that owner.
pub fn Inputs(Name: &str) -> &'static [Input_Declaration] {
	for Gate in ::VerificationMatrix::Registry::Gate_Inputs() {
		if Gate.Name == Name {
			return Gate.Inputs;
		}
	}

	Find(Name).map(|Each| Each.Inputs).unwrap_or(&[])
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn NegativeControlRejectsEmptyGateCheckAndOutcomeRows() {
		let Rows = All_Containers();

		assert_eq!(Rows.len(), All().len());

		assert!(Rows.iter().all(|Each| Each.Validate().is_ok()));

		let mut Empty = All()[0].As_Container();

		Empty.Body.Name = "";

		assert!(Empty.Validate().is_err());

		let Good = crate::Gate::Outcome::GateOutcomeRow::New("Check", Ok(()));

		assert!(Good.As_Container("Check").Validate().is_ok());

		let Bad = crate::Gate::Outcome::GateOutcomeRow {
			Name: String::new(),

			Passed: true,

			Detail: String::from("ok"),
		};

		assert!(Bad.As_Container("Bad").Validate().is_err());

		assert!(crate::Gate::Stage::Validate_Outcomes(&[Bad]).is_err());

		assert!(crate::Gate::Stage::Validate_Outcomes(&[Good]).is_ok());
	}

	#[test]
	fn catalogue() {
		Composite::Vocabulary::Catalogue::Validate::Fn().expect("catalogue validates");
	}

	#[test]
	fn catalogue_count() {
		let Count = Composite::Vocabulary::Catalogue::Lookup::Count::Fn();
		assert_eq!(Count, 48, "catalogue has {Count} addresses, expected 48");
	}

	#[test]
	fn assembly_declaration() {
		::MaintainDeclaration::Assembly::Declaration().Check().expect("assembly declaration");
	}

	#[test]
	fn assembly_graph() {
		::MaintainDeclaration::Assembly::Graph().expect("assembly graph");
	}

	#[test]
	fn connective_fold() {
		crate::Gate::Check::State::Checks::Connective_Fold::Fn().expect("connective_fold");
	}

	#[test]
	fn factory_manifest() {
		crate::Gate::Check::State::Checks::Factory_Manifest::Fn().expect("factory_manifest");
	}

	#[test]
	fn cfg_round_trip() {
		crate::Gate::Check::State::Checks::Cfg_Round_Trip::Fn().expect("cfg_round_trip");
	}

	#[test]
	fn provider_qualified() {
		crate::Gate::Check::State::Checks::Provider_Qualified::Fn().expect("provider_qualified");
	}

	#[test]
	fn report_message() {
		crate::Gate::Check::State::Checks::Report_Message::Fn().expect("report_message");
	}

	#[test]
	fn pulse_ring() {
		crate::Gate::Check::State::Pulse::Pulse_Ring::Fn().expect("pulse_ring");
	}

	#[test]
	fn error_declarations() {
		crate::Gate::Check::State::Checks::Error_Declarations::Fn().expect("error_declarations");
	}

	#[test]
	fn connective_round_trip() {
		crate::Gate::Check::Contract::RoundTrip::Connective_Round_Trip::Fn().expect("connective_round_trip");
	}

	#[test]
	fn cell_round_trip() {
		crate::Gate::Check::Contract::RoundTrip::Cell_Round_Trip::Fn().expect("cell_round_trip");
	}

	#[test]
	fn activation_round_trip() {
		crate::Gate::Check::Contract::RoundTrip::Activation_Round_Trip::Fn().expect("activation_round_trip");
	}

	#[test]
	fn build_round_trip() {
		crate::Gate::Check::Contract::RoundTrip::Build_Round_Trip::Fn().expect("build_round_trip");
	}

	#[test]
	fn composite_pure() {
		crate::Gate::Check::Contract::Reports::Composite_Pure::Fn().expect("composite_pure");
	}

	#[test]
	fn report_words() {
		crate::Gate::Check::Contract::RoundTrip::Report_Words::Fn().expect("report_words");
	}

	#[test]
	fn pulse_watch_span() {
		crate::Gate::Check::State::Pulse::Pulse_Watch_Span::Fn().expect("pulse_watch_span");
	}

	#[test]
	fn store_digest() {
		crate::Gate::Check::State::Checks::Store_Digest::Fn().expect("store_digest");
	}

	#[test]
	fn declarations() {
		crate::Gate::Check::Contract::Reports::Declarations::Fn().expect("declarations");
	}

	#[test]
	fn store_emit() {
		crate::Gate::Check::Contract::Reports::Store_Emit::Fn().expect("store_emit");
	}

	#[test]
	fn cfg_check_lines() {
		crate::Gate::Check::Contract::RoundTrip::Cfg_Check_Lines::Fn().expect("cfg_check_lines");
	}

	#[test]
	fn assembly_round_trip() {
		crate::Gate::Check::Contract::RoundTrip::Assembly_Round_Trip::Fn().expect("assembly_round_trip");
	}

	#[test]
	fn report_error_line() {
		crate::Gate::Check::Contract::Reports::Report_Error_Line::Fn().expect("report_error_line");
	}

	#[test]
	fn factory_local() {
		crate::Gate::Check::Surface::Internal::Factory_Local::Fn().expect("factory_local");
	}
}

use ::GeneratorRegistry::Input::Declare_Digest::Fn as Declare_Digest;
use ::GeneratorRegistry::Input::Declare_File::Fn as Declare_File;
use ::GeneratorRegistry::Input::Input_Declaration::Struct as Input_Declaration;
