//! # Gate::Checks: the typed bounded checks of `Gate::Fn`
//!
//! ## Contract
//!
//! - `All() -> &'static [Check]`: every `Gate::Fn` shared-model check in
//!   execution order, one row per check (`Name`, `Description`, `Needs_Root`,
//!   `Inputs`, `Cache`, `Run`). `Gate::Fn` iterates these rows and appends
//!   `Registry::Derivation_Gates()`; the monolith is split into bounded checks
//!   that `Validate::Select` can select individually and `Gate::Incremental`
//!   can cache independently.
//! - `Inputs(Name) -> &'static [Input_Declaration]`: the declared inputs of one
//!   check. Named gates already declared in
//!   `VerificationMatrix::Registry::Gate_Inputs()` resolve through that one
//!   owner; every other row carries its own declarations here. No input list is
//!   duplicated.
//! - `Find(Name)`: look one check row up by name.
//! - `Cache`: whether the check has a complete declared input/output contract
//!   and is worth caching. File-based checks with complete declared inputs
//!   (including `FixtureEnvironment`, `GenerationRegistryCheck`,
//!   `GenerationSpliceCheck`, `KnowledgeDCEServicesCheck`, the generation
//!   provenance/TypeScript checks, `GenerationCollisionCheck` whose
//!   compiled-ledger inputs are declared in full and the surface/profile checks
//!   whose declarations cover every read) are `Cache: true`; fast pure in-memory
//!   checks and broad-read checks whose inputs are not fully represented by a
//!   cheap digest set (`TemplateCheck`, `ProfileMatrixCheck`,
//!   `VerificationMatrixCheck`) stay `Cache: false` in the declared-input slot
//!   and instead own a complete-digest outcome cache inside their check owner
//!   (`TemplateCheck`, `ProfileMatrixCheck`, `VerificationMatrixCheck` use
//!   `Gate::Complete_Inputs::Digest` over every read plus the shared
//!   `Validate::Incremental`/`Hosted::Stage::Cache` ledger). `ShardProvenanceCheck`
//!   also stays `Cache: false`: it verifies the whole store through
//!   `Provenance::Shard::All_Problems` and its per-shard pass outcomes are
//!   recorded in the shared `Validate::Incremental` ledger by
//!   `Provenance::Shard::Verify`; selection still narrows every row by its
//!   `Inputs`.
//! - `MUST NOT` weaken a check: every row calls the same existing owner
//!   (`Gate::Check::*`, `Gate::Generation::Check::*`,
//!   `VerificationMatrix::Gate`) with the same name and result as the former
//!   `Gate_Inner` inline list.
//! - `MUST NOT` write: every runner is a read-only check.
//!
//! ## Limits
//!
//! - Pure in-memory model checks read compiled crate behavior; their `Inputs`
//!   name the model crate sources for selection, but they are `Cache: false`
//!   because their cost is negligible and compiled behavior is not a file
//!   digest. `TemplateCheck`, `ProfileMatrixCheck` and `VerificationMatrixCheck`
//!   read broad template/Tauri/matrix test files outside their declared
//!   selection inputs and therefore keep `Cache: false`; their owning check
//!   bodies cache the pass outcome with a complete `Hosted::Scan` stamp-cached
//!   input digest and never cache failures, and full/release runs bypass the
//!   outcome cache through `LAND_GATE_OUTCOME_RECHECK` or
//!   `LAND_REACTOR_BUILD=0`. `ShardProvenanceCheck` reads the whole
//!   `Target/Knowledge.redb` through `Provenance::Shard::All_Problems`; its
//!   per-shard pass outcomes are recorded in the shared `Validate::Incremental`
//!   ledger (`Maintain.Provenance.Shard`) and failed shards are never
//!   recorded.
//! - Derivation gates are not rows here; `Registry::Derivation_Gates` owns them
//!   and `Gate::Incremental` runs them after these rows in registry order.

/// One bounded `Gate::Fn` check.
#[derive(Clone, Copy)]
pub struct Check {
	/// Gate outcome name (unchanged from `Gate::Fn`).
	pub Name:&'static str,

	/// Short check description.
	pub Description:&'static str,

	/// Whether the runner needs the resolved Land root.
	pub Needs_Root:bool,

	/// Declared inputs for selection and cache identity; empty when the named
	/// gate's inputs are owned by `VerificationMatrix::Registry::Gate_Inputs`.
	pub Inputs:&'static [Input_Declaration],

	/// Whether a pass outcome can be cached by declared digests.
	pub Cache:bool,

	/// The check runner.
	pub Run:fn(&std::path::Path) -> Result<(), String>,
}

macro_rules! inputs {

	($($Path:literal),* $(,)?) => {
		&[$(Declare_File($Path)),*]
	};
}

macro_rules! rootless {
	($Name:ident, $Path:path) => {
		fn $Name(_Root:&std::path::Path) -> Result<(), String> { $Path() }
	};
}

rootless!(Run_Connective_Fold, crate::Gate::Check::State::Connective_Fold::Fn);

rootless!(
	Run_Factory_Manifest,
	crate::Gate::Check::State::Factory_Manifest::Fn
);

rootless!(Run_Cfg_Round_Trip, crate::Gate::Check::State::Cfg_Round_Trip::Fn);

rootless!(
	Run_Provider_Qualified,
	crate::Gate::Check::State::Provider_Qualified::Fn
);

rootless!(Run_Report_Message, crate::Gate::Check::State::Report_Message::Fn);

rootless!(Run_Pulse_Ring, crate::Gate::Check::State::Pulse_Ring::Fn);

rootless!(
	Run_Error_Declarations,
	crate::Gate::Check::State::Error_Declarations::Fn
);

rootless!(
	Run_Connective_Round_Trip,
	crate::Gate::Check::Contract::Connective_Round_Trip::Fn
);

rootless!(
	Run_Cell_Round_Trip,
	crate::Gate::Check::Contract::Cell_Round_Trip::Fn
);

rootless!(
	Run_Activation_Round_Trip,
	crate::Gate::Check::Contract::Activation_Round_Trip::Fn
);

rootless!(
	Run_Build_Round_Trip,
	crate::Gate::Check::Contract::Build_Round_Trip::Fn
);

rootless!(Run_Composite_Pure, crate::Gate::Check::Contract::Composite_Pure::Fn);

rootless!(Run_Report_Words, crate::Gate::Check::Contract::Report_Words::Fn);

rootless!(
	Run_Pulse_Watch_Span,
	crate::Gate::Check::State::Pulse_Watch_Span::Fn
);

rootless!(Run_Store_Digest, crate::Gate::Check::State::Store_Digest::Fn);

rootless!(Run_Declarations, crate::Gate::Check::Contract::Declarations::Fn);

rootless!(Run_Store_Emit, crate::Gate::Check::Contract::Store_Emit::Fn);

rootless!(
	Run_Cfg_Check_Lines,
	crate::Gate::Check::Contract::Cfg_Check_Lines::Fn
);

rootless!(
	Run_Assembly_Round_Trip,
	crate::Gate::Check::Contract::Assembly_Round_Trip::Fn
);

rootless!(
	Run_Report_Error_Line,
	crate::Gate::Check::Contract::Report_Error_Line::Fn
);

rootless!(Run_Factory_Local, crate::Gate::Check::Surface::Factory_Local::Fn);

rootless!(Run_Codegen_Check, crate::Gate::Check::Surface::Codegen_Check::Fn);

rootless!(
	Run_Implementation_State_Check,
	crate::Gate::Check::Surface::Implementation_State_Check::Fn
);

rootless!(
	Run_Services_Parity,
	crate::Gate::Check::Surface::Services_Parity::Fn
);

rootless!(
	Run_Fixture_Environment,
	crate::Gate::Check::Surface::Fixture_Environment::Fn
);

rootless!(
	Run_Mountain_Source_Generated_Check,
	crate::Gate::Check::Surface::Mountain_Source_Generated_Check::Fn
);

rootless!(
	Run_Track_Model_Check,
	crate::Gate::Check::Surface::Track_Model_Check::Fn
);

rootless!(
	Run_Generation_Registry_Check,
	crate::Gate::Generation::Check::Generation_Registry_Check::Fn
);

rootless!(
	Run_Generation_Collision_Check,
	crate::Gate::Generation::Check::Generation_Collision_Check::Fn
);

rootless!(
	Run_Generation_Splice_Check,
	crate::Gate::Generation::Check::Generation_Splice_Check::Fn
);

rootless!(
	Run_Generation_Provenance_Check,
	crate::Gate::Generation::Check::Generation_Provenance_Check::Fn
);

rootless!(
	Run_TypeScript_Validity,
	crate::Gate::Generation::Check::TypeScript_Validity_Check::Fn
);

rootless!(Run_DTO_Parity, crate::Gate::Check::State::DTO_Parity::Fn);

rootless!(Run_Template_Check, crate::Gate::Check::Surface::Template_Check::Fn);

rootless!(
	Run_Profile_Matrix_Check,
	crate::Gate::Check::Surface::Profile_Matrix_Check::Fn
);

rootless!(
	Run_Variant_Coverage_Check,
	crate::Gate::Check::Surface::Variant_Coverage_Check::Fn
);

rootless!(
	Run_Knowledge_DCE_Services_Check,
	crate::Gate::Check::Surface::Knowledge_DCE_Services_Check::Fn
);

rootless!(
	Run_Knowledge_DCE_Profile_Check,
	crate::Gate::Check::Surface::Knowledge_DCE_Profile_Check::Fn
);

rootless!(
	Run_Knowledge_DCE_Route_Check,
	crate::Gate::Check::Surface::Knowledge_DCE_Route_Check::Fn
);

rootless!(
	Run_Contribution_Graph_Check,
	crate::Gate::Check::Surface::Contribution_Graph_Check::Fn
);

rootless!(
	Run_Build_Environment_Read_Check,
	crate::Gate::Check::Surface::Build_Environment_Read_Check::Fn
);

fn Run_Catalogue(_Root:&std::path::Path) -> Result<(), String> {
	Composite::Vocabulary::Catalogue::Validate::Fn()
}

fn Run_Catalogue_Count(_Root:&std::path::Path) -> Result<(), String> {
	match Composite::Vocabulary::Catalogue::Lookup::Count::Fn() == 48 {
		true => Ok(()),

		false => {
			Err(format!(
				"catalogue has {} addresses, expected 48",
				Composite::Vocabulary::Catalogue::Lookup::Count::Fn()
			))
		},
	}
}

fn Run_Assembly_Declaration(_Root:&std::path::Path) -> Result<(), String> {
	Assembly::Declaration().Check()
}

fn Run_Assembly_Graph(_Root:&std::path::Path) -> Result<(), String> {
	Assembly::Graph().map(|_| ())
}

const VERIFICATION_MATRIX_CHECK:&str = "VerificationMatrixCheck";

const VERIFICATION_MATRIX_SCHEMA:&str = "land.verification-matrix-check/1";

const VERIFICATION_MATRIX_OWNER:&str =
	"Element/Maintain/Configuration/Source/Gate/Checks.rs";

fn Verification_Matrix_Generator() -> String {
	format!("Maintain.Gate.VerificationMatrixCheck@{VERIFICATION_MATRIX_SCHEMA}")
}

/// Complete declared inputs of the verification-matrix check: its compiled
/// sources plus every matrix-referenced unit/vitest test file and checked-in
/// evidence path.
pub fn Verification_Matrix_Inputs() -> Vec<&'static str> {
	let mut Out:Vec<&'static str> = vec![
		"Element/Maintain/Configuration/Source/Gate.rs",
		"Element/Maintain/Configuration/Source/Gate/Checks.rs",
		"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
		"Element/Maintain/Configuration/Source/VerificationMatrix",
		"Element/Maintain/Configuration/Source/VerificationMatrix.rs",
		"Element/Maintain/VerificationMatrix/Source",
		"Element/Maintain/Configuration/Source/Registry.rs",
		"Element/Maintain/GeneratorRegistry/Source/Library.rs",
		"Element/Maintain/Configuration/Source/Registry",
		"Element/Maintain/Scenario/Source",
	];

	let Collect_Control = |Control:&::VerificationMatrix::Model::Negative_Control,
	                       Out:&mut Vec<&'static str>| {
		if matches!(
			Control.Kind,
			::VerificationMatrix::Model::Control_Kind::Unit_Test
				| ::VerificationMatrix::Model::Control_Kind::Vitest_Test
		) {
			if let Some((Path, _)) = Control.Reference.split_once('#') {
				Out.push(Path);
			}
		}
	};

	for Row in ::VerificationMatrix::Registry::Rows() {
		for Test in Row.Unit_Tests.iter().chain(Row.Vitest_Tests.iter()) {
			Out.push(Test.Path);
		}

		for Control in Row.Negative_Controls {
			Collect_Control(Control, &mut Out);
		}

		for Evidence in Row.Evidence {
			if !Evidence.Path.contains('<') {
				Out.push(Evidence.Path);
			}
		}

		for Probe in Row.Packaged_Probes {
			for Evidence in Probe.Evidence {
				if !Evidence.Path.contains('<') {
					Out.push(Evidence.Path);
				}
			}

			for Control in Probe.Negative_Controls {
				Collect_Control(Control, &mut Out);
			}
		}
	}

	Out.sort_unstable();

	Out.dedup();

	Out
}

/// Complete semantic input digest of the verification-matrix check.
pub fn Verification_Matrix_Input_Digest(Root:&std::path::Path) -> String {
	let Inputs = Verification_Matrix_Inputs();

	crate::Gate::Complete_Inputs::Digest(Root, &Inputs)
}

/// Probe the cached verification-matrix pass outcome for tests and reports.
pub fn Verification_Matrix_Cache_Probe(
	Root:&std::path::Path,
) -> Result<Hosted::Stage::Cache::Probe, String> {
	let Digest = Verification_Matrix_Input_Digest(Root);

	let Config = [
		("check", VERIFICATION_MATRIX_CHECK),
		("schema", VERIFICATION_MATRIX_SCHEMA),
	];

	crate::Gate::Generation::At::Outcome_Cache::Probe(
		Root,

		VERIFICATION_MATRIX_CHECK,

		"outcome",

		&Digest,

		VERIFICATION_MATRIX_OWNER,

		&Verification_Matrix_Generator(),

		&Config,
	)
}

/// Record a passing verification-matrix outcome for tests and reports.
pub fn Verification_Matrix_Cache_Record(Root:&std::path::Path) -> bool {
	let Digest = Verification_Matrix_Input_Digest(Root);

	let Config = [
		("check", VERIFICATION_MATRIX_CHECK),
		("schema", VERIFICATION_MATRIX_SCHEMA),
	];

	crate::Gate::Generation::At::Outcome_Cache::Record(
		Root,

		VERIFICATION_MATRIX_CHECK,

		"outcome",

		&Digest,

		VERIFICATION_MATRIX_OWNER,

		&Verification_Matrix_Generator(),

		&Config,
	)
}

/// Evict a recorded verification-matrix outcome.
pub fn Verification_Matrix_Cache_Invalidate(Root:&std::path::Path) -> bool {
	let Digest = Verification_Matrix_Input_Digest(Root);

	let Config = [
		("check", VERIFICATION_MATRIX_CHECK),
		("schema", VERIFICATION_MATRIX_SCHEMA),
	];

	crate::Gate::Generation::At::Outcome_Cache::Invalidate(
		Root,

		VERIFICATION_MATRIX_CHECK,

		"outcome",

		&Digest,

		VERIFICATION_MATRIX_OWNER,

		&Verification_Matrix_Generator(),

		&Config,
	)
}

/// Complete declared inputs of the template projection check.
pub fn Template_Check_Inputs() -> &'static [&'static str] {
	crate::Gate::Check::Surface::Template_Check::Declared_Inputs()
}

/// Complete semantic input digest of the template projection check.
pub fn Template_Check_Input_Digest(Root:&std::path::Path) -> String {
	crate::Gate::Check::Surface::Template_Check::Input_Digest(Root)
}

/// Probe the cached template-check outcome.
pub fn Template_Check_Cache_Probe(
	Root:&std::path::Path,
) -> Result<Hosted::Stage::Cache::Probe, String> {
	crate::Gate::Check::Surface::Template_Check::Cache_Probe(Root)
}

/// Record a passing template-check outcome.
pub fn Template_Check_Cache_Record(Root:&std::path::Path) -> bool {
	crate::Gate::Check::Surface::Template_Check::Cache_Record(Root)
}

/// Evict a recorded template-check outcome.
pub fn Template_Check_Cache_Invalidate(Root:&std::path::Path) -> bool {
	crate::Gate::Check::Surface::Template_Check::Cache_Invalidate(Root)
}

/// Complete declared inputs of the profile-matrix check.
pub fn Profile_Matrix_Check_Inputs() -> &'static [&'static str] {
	crate::Gate::Check::Surface::Profile_Matrix_Check::Declared_Inputs()
}

/// Complete semantic input digest of the profile-matrix check.
pub fn Profile_Matrix_Check_Input_Digest(Root:&std::path::Path) -> String {
	crate::Gate::Check::Surface::Profile_Matrix_Check::Input_Digest(Root)
}

/// Probe the cached profile-matrix outcome.
pub fn Profile_Matrix_Check_Cache_Probe(
	Root:&std::path::Path,
) -> Result<Hosted::Stage::Cache::Probe, String> {
	crate::Gate::Check::Surface::Profile_Matrix_Check::Cache_Probe(Root)
}

/// Record a passing profile-matrix outcome.
pub fn Profile_Matrix_Check_Cache_Record(Root:&std::path::Path) -> bool {
	crate::Gate::Check::Surface::Profile_Matrix_Check::Cache_Record(Root)
}

/// Evict a recorded profile-matrix outcome.
pub fn Profile_Matrix_Check_Cache_Invalidate(Root:&std::path::Path) -> bool {
	crate::Gate::Check::Surface::Profile_Matrix_Check::Cache_Invalidate(Root)
}

/// Complete declared inputs of the variant-coverage check.
pub fn Variant_Coverage_Check_Inputs() -> &'static [&'static str] {
	crate::Gate::Check::Surface::Variant_Coverage_Check::Declared_Inputs()
}

/// Complete semantic input digest of the variant-coverage check.
pub fn Variant_Coverage_Check_Input_Digest(Root:&std::path::Path) -> String {
	crate::Gate::Check::Surface::Variant_Coverage_Check::Input_Digest(Root)
}

/// Probe the cached variant-coverage outcome.
pub fn Variant_Coverage_Check_Cache_Probe(
	Root:&std::path::Path,
) -> Result<Hosted::Stage::Cache::Probe, String> {
	crate::Gate::Check::Surface::Variant_Coverage_Check::Cache_Probe(Root)
}

/// Record a passing variant-coverage outcome.
pub fn Variant_Coverage_Check_Cache_Record(Root:&std::path::Path) -> bool {
	crate::Gate::Check::Surface::Variant_Coverage_Check::Cache_Record(Root)
}

/// Evict a recorded variant-coverage outcome.
pub fn Variant_Coverage_Check_Cache_Invalidate(Root:&std::path::Path) -> bool {
	crate::Gate::Check::Surface::Variant_Coverage_Check::Cache_Invalidate(Root)
}

fn Run_Verification_Matrix(Root:&std::path::Path) -> Result<(), String> {
	let Digest = Verification_Matrix_Input_Digest(Root);

	let Config = [
		("check", VERIFICATION_MATRIX_CHECK),
		("schema", VERIFICATION_MATRIX_SCHEMA),
	];

	let Generator = Verification_Matrix_Generator();

	if let Ok(Probe) = crate::Gate::Generation::At::Outcome_Cache::Probe(
		Root,

		VERIFICATION_MATRIX_CHECK,

		"outcome",

		&Digest,

		VERIFICATION_MATRIX_OWNER,

		&Generator,

		&Config,
	)
	{
		if Probe.Is_Hit() {
			return Ok(());
		}
	}

	let Result = crate::VerificationMatrix::Gate::Check(Root);

	match &Result {
		Ok(()) => {
			let _ = crate::Gate::Generation::At::Outcome_Cache::Record(
				Root,

				VERIFICATION_MATRIX_CHECK,

				"outcome",

				&Digest,

				VERIFICATION_MATRIX_OWNER,

				&Generator,

				&Config,
			);
		},

		Err(_) => {
			let _ = crate::Gate::Generation::At::Outcome_Cache::Invalidate(
				Root,

				VERIFICATION_MATRIX_CHECK,

				"outcome",

				&Digest,

				VERIFICATION_MATRIX_OWNER,

				&Generator,

				&Config,
			);
		},
	}

	Result
}

fn Run_Shard_Provenance_Check(Root:&std::path::Path) -> Result<(), String> {
	let Problems = crate::Provenance::Shard::All_Problems(Root, true)
		.map_err(|Why| format!("shard provenance: {Why}"))?;

	if Problems.is_empty() {
		return Ok(());
	}

	let Shown:Vec<String> = Problems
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

/// Every bounded `Gate::Fn` check in execution order.
pub fn All() -> &'static [Check] {
	static ROWS:&[Check] = &[
		Check {
			Name:"Catalogue",

			Description:"Composite vocabulary catalogue validates",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Substrate/Composite/Source",
			),

			Cache:false,

			Run:Run_Catalogue,
		},
		Check {
			Name:"CatalogueCount",

			Description:"Composite vocabulary catalogue has 48 addresses",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Substrate/Composite/Source",
			),

			Cache:false,

			Run:Run_Catalogue_Count,
		},
		Check {
			Name:"AssemblyDeclaration",

			Description:"Assembly declaration checks",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/MaintainDeclaration/Source/Assembly.rs",
				"Substrate/Composite/Source",
			),

			Cache:false,

			Run:Run_Assembly_Declaration,
		},
		Check {
			Name:"AssemblyGraph",

			Description:"Assembly graph derives",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/MaintainDeclaration/Source/Assembly.rs",
				"Substrate/Composite/Source",
			),

			Cache:false,

			Run:Run_Assembly_Graph,
		},
		Check {
			Name:"ConnectiveFold",

			Description:"Folded graph validates and matches its digest",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/State/Connective_Fold.rs",
				"Element/Maintain/MaintainDeclaration/Source/Assembly.rs",
				"Substrate/Compositional/Source",
				"Substrate/Composite/Source",
			),

			Cache:false,

			Run:Run_Connective_Fold,
		},
		Check {
			Name:"FactoryManifest",

			Description:"Report manifest round-trips and checks",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/State/Factory_Manifest.rs",
				"Substrate/Factory/Source",
				"Substrate/Evidential/Source",
			),

			Cache:false,

			Run:Run_Factory_Manifest,
		},
		Check {
			Name:"CfgRoundTrip",

			Description:"Cfg set validates, renders and parses back",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/State/Cfg_Round_Trip.rs",
				"Substrate/Compositional/Source",
			),

			Cache:false,

			Run:Run_Cfg_Round_Trip,
		},
		Check {
			Name:"ProviderQualified",

			Description:"Qualified provider passes checks",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/State/Provider_Qualified.rs",
				"Substrate/Composite/Source",
			),

			Cache:false,

			Run:Run_Provider_Qualified,
		},
		Check {
			Name:"ReportMessage",

			Description:"Message text, code and id validate",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/State/Report_Message.rs",
				"Substrate/Evidential/Source",
			),

			Cache:false,

			Run:Run_Report_Message,
		},
		Check {
			Name:"PulseRing",

			Description:"Capture ring bounds entries and counts drops",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/State/Pulse_Ring.rs",
				"Substrate/Pulse/Source",
				"Substrate/Evidential/Source",
			),

			Cache:false,

			Run:Run_Pulse_Ring,
		},
		Check {
			Name:"ErrorDeclarations",

			Description:"Error declaration parses one row",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/State/Error_Declarations.rs",
				"Substrate/Factory/Source",
			),

			Cache:false,

			Run:Run_Error_Declarations,
		},
		Check {
			Name:"ConnectiveRoundTrip",

			Description:"Folded graph round-trips through text",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/Contract/Connective_Round_Trip.rs",
				"Element/Maintain/MaintainDeclaration/Source/Assembly.rs",
				"Substrate/Compositional/Source",
			),

			Cache:false,

			Run:Run_Connective_Round_Trip,
		},
		Check {
			Name:"CellRoundTrip",

			Description:"Cell round-trips through text and digest",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/Contract/Cell_Round_Trip.rs",
				"Substrate/Compositional/Source",
			),

			Cache:false,

			Run:Run_Cell_Round_Trip,
		},
		Check {
			Name:"ActivationRoundTrip",

			Description:"Completed activation receipt passes checks",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/Contract/Activation_Round_Trip.rs",
				"Substrate/Operational/Source",
			),

			Cache:false,

			Run:Run_Activation_Round_Trip,
		},
		Check {
			Name:"BuildRoundTrip",

			Description:"Build record round-trips through text and digest",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/Contract/Build_Round_Trip.rs",
				"Substrate/Compositional/Source",
			),

			Cache:false,

			Run:Run_Build_Round_Trip,
		},
		Check {
			Name:"CompositePure",

			Description:"Coordinate join, delta reverse, seal verify and level depth",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/Contract/Composite_Pure.rs",
				"Substrate/Composite/Source",
			),

			Cache:false,

			Run:Run_Composite_Pure,
		},
		Check {
			Name:"ReportWords",

			Description:"Every report word round-trips and messages validate",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/Contract/Report_Words.rs",
				"Substrate/Evidential/Source",
			),

			Cache:false,

			Run:Run_Report_Words,
		},
		Check {
			Name:"PulseWatchSpan",

			Description:"Span arithmetic and watch matching",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/State/Pulse_Watch_Span.rs",
				"Substrate/Pulse/Source",
				"Substrate/Evidential/Source",
			),

			Cache:false,

			Run:Run_Pulse_Watch_Span,
		},
		Check {
			Name:"StoreDigest",

			Description:"Store digest equals backplane digest",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/State/Store_Digest.rs",
				"Substrate/Projective/Source",
				"Substrate/Compositional/Source",
			),

			Cache:false,

			Run:Run_Store_Digest,
		},
		Check {
			Name:"Declarations",

			Description:"Error and flag declarations parse two rows",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/Contract/Declarations.rs",
				"Substrate/Factory/Source",
			),

			Cache:false,

			Run:Run_Declarations,
		},
		Check {
			Name:"StoreEmit",

			Description:"Empty cfg inputs emit no flags",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/Contract/Store_Emit.rs",
				"Substrate/Store/Source/Build/Emit.rs",
			),

			Cache:false,

			Run:Run_Store_Emit,
		},
		Check {
			Name:"CfgCheckLines",

			Description:"Cfg check lines round-trip",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/Contract/Cfg_Check_Lines.rs",
				"Substrate/Compositional/Source",
			),

			Cache:false,

			Run:Run_Cfg_Check_Lines,
		},
		Check {
			Name:"AssemblyRoundTrip",

			Description:"Assembly declaration round-trips through text",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/Contract/Assembly_Round_Trip.rs",
				"Element/Maintain/MaintainDeclaration/Source/Assembly.rs",
				"Substrate/Composite/Source",
			),

			Cache:false,

			Run:Run_Assembly_Round_Trip,
		},
		Check {
			Name:"ReportErrorLine",

			Description:"Error line formats tab-separated fields",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/Contract/Report_Error_Line.rs",
				"Substrate/Evidential/Source",
			),

			Cache:false,

			Run:Run_Report_Error_Line,
		},
		Check {
			Name:"FactoryLocal",

			Description:"Factory local table compiles one entry",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/Surface/Factory_Local.rs",
				"Substrate/Factory/Source",
			),

			Cache:false,

			Run:Run_Factory_Local,
		},
		Check {
			Name:"CodegenCheck",

			Description:"Maintain Codegen --Check for every generator (R19)",

			Needs_Root:false,

			Inputs:&[],

			Cache:true,

			Run:Run_Codegen_Check,
		},
		Check {
			Name:"ImplementationStateCheck",

			Description:"Stored implementation-state rows equal a fresh derivation",

			Needs_Root:false,

			Inputs:&[],

			Cache:true,

			Run:Run_Implementation_State_Check,
		},
		Check {
			Name:"Services_Parity",

			Description:"Authored Services manifest and committed Services.d.ts agree",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/Surface/Services_Parity.rs",
				"Element/Maintain/CodegenServices/Source/Services",
				"Element/Maintain/CodegenServices/Source/Services/Record/Manifest.rs",
				"Element/Sky/Source/Function/Sky/Bridge/Services.d.ts",
				"Element/Rest/Generated/Fact",
				"Target/Knowledge.redb",
			),

			Cache:true,

			Run:Run_Services_Parity,
		},
		Check {
			Name:"FixtureEnvironment",

			Description:"Store fixture environment: determinism, provenance, digests, poison",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/Surface/Fixture_Environment.rs",
				"Element/Maintain/Fixture/Source/Environment.rs",
				"Target/Knowledge.redb",
				"Dependency/Microsoft/Dependency/Editor/src",
			),

			Cache:true,

			Run:Run_Fixture_Environment,
		},
		Check {
			Name:"MountainSourceGeneratedCheck",

			Description:"Generated Mountain Rest tree equals a fresh emit",

			Needs_Root:false,

			Inputs:&[],

			Cache:true,

			Run:Run_Mountain_Source_Generated_Check,
		},
		Check {
			Name:"TrackModelCheck",

			Description:"Committed TrackModel.rs equals a fresh derivation",

			Needs_Root:false,

			Inputs:&[],

			Cache:true,

			Run:Run_Track_Model_Check,
		},
		Check {
			Name:"GenerationRegistryCheck",

			Description:"Discovered generators match the typed generation ledger",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Generation.rs",
				"Element/Maintain/Configuration/Source/Gate/Generation/Check/Generation_Registry_Check.rs",
				"Element/Maintain/Configuration/Source/Gate/Generation/At/Generation_Registry_Check_At.rs",
				"Element/Maintain/Configuration/Source/Gate/Generation/Discover/Generation_Discover.rs",
				"Element/Maintain/Configuration/Source/Gate/Generation/Discover/Generation_Discovered.rs",
				"Element/Maintain/Configuration/Source/Gate/Generation/Discover/Generation_Root.rs",
				"Element/Maintain/Configuration/Source/Registry.rs",
				"Element/Maintain/GeneratorRegistry/Source/Library.rs",
				"Element/Maintain/Configuration/Source/Registry",
				"Element/Maintain/Configuration/Source/Codegen/Engine/All",
				"Element/Mountain/Composition/Configuration/Source/Pipeline/Run.rs",
				"Element/Maintain/Implementation/Source/Library.rs",
				"Element/Maintain/Implementation/Source",
				"Element/Maintain/Configuration/Source",
				"Element/Maintain/Derive/Source",
				"Element/Maintain/DeriveEditor/Source",
				"Element/Maintain/DeriveChannel/Source",
				"Element/Maintain/DeriveSkyChannel/Source",
				"Element/Maintain/DeriveHandler/Source",
				"Element/Maintain/DeriveDTO/Source",
				"Element/Maintain/DeriveReverse/Source",
				"Element/Maintain/DeriveTransport/Source",
				"Element/Maintain/DeriveImplementation/Source",
				"Element/Maintain/DeriveRun/Source",
				"Element/Maintain/DeriveFactKeys/Source",
				"Element/Maintain/DeriveDiscard/Source",
				"Element/Maintain/DeriveRuntime/Source",
				"Element/Maintain/DeriveTrack/Source",
				"Substrate/Store/Source/Build",
				"Element/Maintain/CodegenEngine/Source",
				"Element/Maintain/CodegenOutput/Source",
				"Element/Maintain/CodegenProduct/Source",
				"Element/Maintain/CodegenSync/Source",
				"Element/Maintain/CodegenContract/Source",
				"Element/Maintain/CodegenDTO/Source",
				"Element/Maintain/CodegenDTOModel/Source",
				"Element/Maintain/CodegenTier/Source",
				"Element/Maintain/CodegenTransport/Source",
				"Element/Maintain/CodegenDiagnosticRegistry/Source",
				"Element/Maintain/CodegenDirectoryFence/Source",
				"Element/Maintain/CodegenEndpoint/Source",
				"Element/Maintain/CodegenEnvironmentDescriptor/Source",
				"Element/Maintain/CodegenEnvironmentRegistry/Source",
				"Element/Maintain/CodegenIdentity/Source",
				"Element/Maintain/CodegenLanguageFeatureSurface/Source",
				"Element/Maintain/CodegenMainThreadProtocol/Source",
				"Element/Maintain/CodegenObjectOwnership/Source",
				"Element/Maintain/CodegenPathLayout/Source",
				"Element/Maintain/CodegenProtocol/Source",
				"Element/Maintain/CodegenReverse/Source",
				"Element/Maintain/CodegenServices/Source",
				"Element/Maintain/CodegenSkyBridgeAdapters/Source",
				"Element/Maintain/CodegenTransport/Source",
				"Element/Maintain/CodegenTerminalRegistry/Source",
				"Element/Maintain/CodegenURISchemeRegistry/Source",
				"Element/Maintain/CodegenValueConverters/Source",
				"Element/Mountain/Composition/Configuration/Source",
				"Element/Exchange/Configuration/Source",
				"Element/Common/Configuration/Source",
			),

			Cache:true,

			Run:Run_Generation_Registry_Check,
		},
		Check {
			Name:"GenerationCollisionCheck",

			Description:"One producer per generation output path or section",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Generation.rs",
				"Element/Maintain/Configuration/Source/Gate/Generation/Check/Generation_Collision_Check.rs",
				"Element/Maintain/Configuration/Source/Gate/Generation/At/Generation_Collision_Check_At.rs",
				"Element/Maintain/Configuration/Source/Registry.rs",
				"Element/Maintain/GeneratorRegistry/Source/Library.rs",
				"Element/Maintain/Configuration/Source/Registry",
			),

			Cache:true,

			Run:Run_Generation_Collision_Check,
		},
		Check {
			Name:"GenerationSpliceCheck",

			Description:"Code-text splicing is allowlisted per generator source",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Generation.rs",
				"Element/Maintain/Configuration/Source/Gate/Generation/Check/Generation_Splice_Check.rs",
				"Element/Maintain/Configuration/Source/Gate/Generation/At/Generation_Splice_Check_At.rs",
				"Element/Maintain/Configuration/Source/Registry.rs",
				"Element/Maintain/GeneratorRegistry/Source/Library.rs",
				"Element/Maintain/Configuration/Source/Registry",
				"Element/Maintain/Configuration/Source",
				"Element/Maintain/CodegenEngine/Source",
				"Element/Maintain/CodegenOutput/Source",
				"Element/Maintain/CodegenProduct/Source",
				"Element/Maintain/CodegenSync/Source",
				"Element/Maintain/CodegenContract/Source",
				"Element/Maintain/CodegenDTO/Source",
				"Element/Maintain/CodegenDTOModel/Source",
				"Element/Maintain/CodegenTier/Source",
				"Element/Maintain/CodegenTransport/Source",
				"Element/Maintain/CodegenDiagnosticRegistry/Source",
				"Element/Maintain/CodegenDirectoryFence/Source",
				"Element/Maintain/CodegenEndpoint/Source",
				"Element/Maintain/CodegenEnvironmentDescriptor/Source",
				"Element/Maintain/CodegenEnvironmentRegistry/Source",
				"Element/Maintain/CodegenIdentity/Source",
				"Element/Maintain/CodegenLanguageFeatureSurface/Source",
				"Element/Maintain/CodegenMainThreadProtocol/Source",
				"Element/Maintain/CodegenObjectOwnership/Source",
				"Element/Maintain/CodegenPathLayout/Source",
				"Element/Maintain/CodegenProtocol/Source",
				"Element/Maintain/CodegenReverse/Source",
				"Element/Maintain/CodegenServices/Source",
				"Element/Maintain/CodegenSkyBridgeAdapters/Source",
				"Element/Maintain/CodegenTransport/Source",
				"Element/Maintain/CodegenTerminalRegistry/Source",
				"Element/Maintain/CodegenURISchemeRegistry/Source",
				"Element/Maintain/CodegenValueConverters/Source",
				"Element/Maintain/Derive/Source",
				"Element/Maintain/DeriveEditor/Source",
				"Element/Maintain/DeriveChannel/Source",
				"Element/Maintain/DeriveSkyChannel/Source",
				"Element/Maintain/DeriveHandler/Source",
				"Element/Maintain/DeriveDTO/Source",
				"Element/Maintain/DeriveReverse/Source",
				"Element/Maintain/DeriveTransport/Source",
				"Element/Maintain/DeriveImplementation/Source",
				"Element/Maintain/DeriveRun/Source",
				"Element/Maintain/DeriveFactKeys/Source",
				"Element/Maintain/DeriveDiscard/Source",
				"Element/Maintain/DeriveRuntime/Source",
				"Element/Maintain/DeriveTrack/Source",
				"Element/Mountain/Composition/Configuration/Source",
				"Element/Maintain/Implementation/Source",
				"Substrate/Store/Source/Build",
				"Element/Exchange/Configuration/Source",
				"Element/Common/Configuration/Source",
			),

			Cache:true,

			Run:Run_Generation_Splice_Check,
		},
		Check {
			Name:"GenerationProvenanceCheck",

			Description:"Generated outputs carry the producer banner",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Generation.rs",
				"Element/Maintain/Configuration/Source/Gate/Generation/Check/Generation_Provenance_Check.rs",
				"Element/Maintain/Configuration/Source/Gate/Generation/At/Generation_Provenance_Check_At.rs",
				"Element/Maintain/Configuration/Source/Registry.rs",
				"Element/Maintain/GeneratorRegistry/Source/Library.rs",
				"Element/Maintain/Configuration/Source/Registry",
				".config/land/generated",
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

			Run:Run_Generation_Provenance_Check,
		},
		Check {
			Name:"TypeScriptValidity",

			Description:"Every generated TypeScript output type-checks through tsrs",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Generation.rs",
				"Element/Maintain/Configuration/Source/Gate/Generation/Check/TypeScript_Validity_Check.rs",
				"Element/Maintain/Configuration/Source/Gate/Generation/At/TypeScript_Validity_Check_At.rs",
				"Element/Maintain/Configuration/Source/Registry.rs",
				"Element/Maintain/GeneratorRegistry/Source/Library.rs",
				"Element/Maintain/Generator/Source/TypeCheck.rs",
				"Element/Maintain/Configuration/Source/Registry",
				".config/land/generated",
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
			Name:"DTOParity",

			Description:"Mountain DTO classification and generated DTO outputs are fresh",

			Needs_Root:false,

			Inputs:&[],

			Cache:true,

			Run:Run_DTO_Parity,
		},
		Check {
			Name:"TemplateCheck",

			Description:"Generated template projections equal authored sources",

			Needs_Root:false,

			Inputs:&[],

			Cache:false,

			Run:Run_Template_Check,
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
			Name:"KnowledgeDCEServicesCheck",

			Description:"Rest disable witness and derived service graph agree",

			Needs_Root:false,

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Gate/Checks.rs"),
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
			],

			Cache:true,

			Run:Run_Knowledge_DCE_Services_Check,
		},
		Check {
			Name:"KnowledgeDCEProfileCheck",

			Description:"Typed profile decisions equal the build host resolver",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/Surface/Knowledge_DCE_Profile_Check.rs",
				"Element/Maintain/Configuration/Source/KnowledgeDCE",
				"Element/Maintain/Generator/Source/KnowledgeDCE",
				".config/land/generated/knowledge-dce",
				".config/land/generated/profiles",
				"Element/Rest/Generated/Fact",
				"Target/Knowledge.redb",
				"Element/Mountain/Cargo.toml",
				"Element/Mountain/tauri.conf.json",
				"Element/Common/Configuration/Source/Domain/Profile",
			),

			Cache:true,

			Run:Run_Knowledge_DCE_Profile_Check,
		},
		Check {
			Name:"KnowledgeDCERouteCheck",

			Description:"Typed route dispatch decisions equal the generated Wind helper",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/Configuration/Source/Gate/Check/Surface/Knowledge_DCE_Route_Check.rs",
				"Element/Maintain/Configuration/Source/KnowledgeDCE",
				"Element/Maintain/Generator/Source/KnowledgeDCE",
				".config/land/generated/knowledge-dce",
				".config/land/generated/profiles",
				"Element/Rest/Generated/Fact",
				"Target/Knowledge.redb",
				"Element/Wind/Source/Service/TauriMainProcessService/Tier/Generated/RouteDispatch.ts",
				"Element/Wind/Source/Utility/Tier.ts",
				"Element/Wind/Source/IPC/ChannelRouteMap.ts",
				"Element/Wind/Source/IPC/Channel.Table.ts",
				"Element/Wind/Source/Service/TauriMainProcessService/Tier/_IsMountainOwnedRoute.ts",
				"Element/Wind/Source/Shim/Type/ShimLevel.ts",
				"Element/Wind/Source/Configuration/Route/Value/Overlays.ts",
				"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",
				"Element/Mountain/Cargo.toml",
				"Element/Mountain/tauri.conf.json",
			),

			Cache:true,

			Run:Run_Knowledge_DCE_Route_Check,
		},
		Check {
			Name:"ContributionGraphCheck",

			Description:"Contribution graph invariants and committed artifacts are fresh",

			Needs_Root:false,

			Inputs:&[],

			Cache:true,

			Run:Run_Contribution_Graph_Check,
		},
		Check {
			Name:"BuildEnvReadCheck",

			Description:"Raw environment reads stay ratcheted outside shared owners",

			Needs_Root:false,

			Inputs:&[],

			Cache:true,

			Run:Run_Build_Environment_Read_Check,
		},
		Check {
			Name:"VerificationMatrixCheck",

			Description:"Verification matrix coverage, references and input declarations",

			Needs_Root:true,

			Inputs:&[],

			Cache:false,

			Run:Run_Verification_Matrix,
		},
		Check {
			Name:"ShardProvenanceCheck",

			Description:"Per-shard Store::Shard Merkle roots, manifests and digests verify clean",

			Needs_Root:true,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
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
	];

	ROWS
}

/// Look one bounded check up by name.
pub fn Find(Name:&str) -> Option<&'static Check> {
	All().iter().find(|Each| Each.Name == Name)
}

/// The declared inputs of one check; named gates owned by
/// `VerificationMatrix::Registry::Gate_Inputs` resolve through that owner.
pub fn Inputs(Name:&str) -> &'static [Input_Declaration] {
	for Gate in ::VerificationMatrix::Registry::Gate_Inputs() {
		if Gate.Name == Name {
			return Gate.Inputs;
		}
	}

	Find(Name).map(|Each| Each.Inputs).unwrap_or(&[])
}

use ::GeneratorRegistry::{Declare_Digest, Declare_File, Input_Declaration};

use ::MaintainDeclaration::Assembly;
