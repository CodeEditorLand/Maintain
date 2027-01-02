//! # Gate::Checks: the typed bounded checks of `Gate::Fn`
//!
//! ## Contract
//!
//! - `All() -> &'static [Check]`: every `Gate::Fn` shared-model check in
//!   execution order, one row per check (`Name`, `Description`, `Needs_Root`,
//!   `Inputs`, `Cache`, `Run`). `Gate::Fn` iterates these rows and appends
//!   `Registry::Derivation::Gates::Fn()`; the monolith is split into bounded
//!   checks that `Validate::Select` can select individually and
//!   `Gate::Incremental` can cache independently.
//! - `Inputs(Name) -> &'static [Input_Declaration]`: the declared inputs of one
//!   check. Named gates already declared in
//!   `VerificationMatrix::Registry::Gate_Inputs()` resolve through that one
//!   owner; every other row carries its own declarations here, and the
//!   `inputs!` macro prepends the single shared Gate/Checks harness input from
//!   `GeneratorRegistry::Input::Derived::Gate_Checks_Source`. No input list is
//!   duplicated.
//! - `Find(Name)`: look one check row up by name.
//! - `Cache`: whether the check has a complete declared input/output contract
//!   and is worth caching. File-based checks with complete declared inputs
//!   (including `FixtureEnvironment`, `GenerationRegistryCheck`,
//!   `GenerationSpliceCheck`, `KnowledgeDCEServicesCheck`, the generation
//!   provenance/TypeScript checks, `GenerationCollisionCheck` whose
//!   compiled-ledger inputs are declared in full and the surface/profile checks
//!   whose declarations cover every read) are `Cache: true`; fast pure
//!   in-memory checks and broad-read checks whose inputs are not fully
//!   represented by a cheap digest set (`TemplateCheck`, `ProfileMatrixCheck`,
//!   `VerificationMatrixCheck`) stay `Cache: false` in the declared-input slot
//!   and instead own a complete-digest outcome cache inside their check owner
//!   (`TemplateCheck`, `ProfileMatrixCheck`, `VerificationMatrixCheck` use
//!   `Gate::Complete_Inputs::Digest` over every read plus the shared
//!   `Validate::Incremental`/`Hosted::Stage::Cache` ledger).
//!   `ShardProvenanceCheck` also stays `Cache: false`: it verifies the whole
//!   store through `Provenance::Shard::All_Problems` and its per-shard pass
//!   outcomes are recorded in the shared `Validate::Incremental` ledger by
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
//!   digest. `TemplateCheck`, `ProfileMatrixCheck` and
//!   `VerificationMatrixCheck` read broad template/Tauri/matrix test files
//!   outside their declared selection inputs and therefore keep `Cache: false`;
//!   their owning check bodies cache the pass outcome with a complete
//!   `Hosted::Scan` stamp-cached input digest and never cache failures, and
//!   full/release runs bypass the outcome cache through
//!   `LAND_GATE_OUTCOME_RECHECK` or `LAND_REACTOR_BUILD=0`.
//!   `ShardProvenanceCheck` reads the whole `Target/Knowledge.redb` through
//!   `Provenance::Shard::All_Problems`; its per-shard pass outcomes are
//!   recorded in the shared `Validate::Incremental` ledger
//!   (`Maintain.Provenance.Shard`) and failed shards are never recorded.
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

	($($Path:literal),* $(,)?) => {
		{
			const Declared:&'static [Input_Declaration] = &[
				Declare_File(::GeneratorRegistry::Input::Derived::Gate_Checks_Source),
				$(Declare_File($Path)),*
			];

			Declared
		}
	};
}

/// Base check inputs plus every generator and derivation source directory
/// derived from `GeneratorRegistry::Generator::Generators::Fn()` / `Derivations()` /
/// `Other_Artifacts()`.
fn Derived_Source_Inputs(Base: &[&'static str]) -> Vec<Input_Declaration> {
	let mut Out: Vec<Input_Declaration> =
		Base.iter().map(|Each| Declare_File(Each)).collect();

	for Directory in ::GeneratorRegistry::Generator::Generator_Source_Directories::Fn()
		.into_iter()
		.chain(::GeneratorRegistry::Derivation::Derivation_Source_Directories::Fn())
	{
		let Declaration = Declare_File(Directory);

		if !Out.contains(&Declaration) {
			Out.push(Declaration);
		}
	}

	Out
}

/// Declared inputs of `GenerationRegistryCheck`: the fixed generation-owner
/// files plus the derived generator and derivation source directories.
fn Generation_Registry_Inputs() -> &'static [Input_Declaration] {
	static CELL: std::sync::OnceLock<Vec<Input_Declaration>> =
		std::sync::OnceLock::new();

	CELL
		.get_or_init(|| {
			Derived_Source_Inputs(&[
				::GeneratorRegistry::Input::Derived::Gate_Checks_Source,

				"Element/Maintain/Configuration/Source/Gate/Generation.rs",

				"Element/Maintain/Configuration/Source/Gate/Generation/Check/Generation_Registry_Check.rs",

				"Element/Maintain/Configuration/Source/Gate/Generation/At/Generation_Registry_Check_At.rs",

				"Element/Maintain/Configuration/Source/Gate/Generation/Discover/Generation_Discover.rs",

				"Element/Maintain/Configuration/Source/Gate/Generation/Discover/Generation_Discovered.rs",

				"Element/Maintain/Configuration/Source/Gate/Generation/Discover/Generation_Root.rs",

				"Element/Maintain/Configuration/Source/Registry.rs",

				"Element/Maintain/GeneratorRegistry/Source",

				"Element/Maintain/Configuration/Source/Registry",

				"Element/Maintain/Configuration/Source/Codegen/Engine/All",

				"Element/Mountain/Composition/Configuration/Source/Pipeline/Run.rs",



				"Element/Maintain/Configuration/Source",

				"Substrate/Store/Source/Build",

				"Element/Mountain/Composition/Configuration/Source",

				"Element/Exchange/Configuration/Source",

				"Element/Common/Configuration/Source",
			])
		})
		.as_slice()
}

/// Declared inputs of `GenerationSpliceCheck`: the fixed generation-owner files
/// plus the derived generator and derivation source directories.
macro_rules! rootless {
	($Name:ident, $Path:path) => {
		fn $Name(_Root: &std::path::Path) -> Result<(), String> { $Path() }
	};
}

rootless!(Run_Codegen_Check, crate::Gate::Check::Surface::Codegen_Check::Fn);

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

/// Complete declared inputs of the template projection check.
pub fn Template_Check_Inputs() -> &'static [&'static str] {
	crate::Gate::Check::Surface::Template_Check::Declared_Inputs()
}

/// Complete semantic input digest of the template projection check.
pub fn Template_Check_Input_Digest(Root: &std::path::Path) -> String {
	crate::Gate::Check::Surface::Template_Check::Input_Digest(Root)
}

/// Probe the cached template-check outcome.
pub fn Template_Check_Cache_Probe(
	Root: &std::path::Path,
) -> Result<Hosted::Stage::Cache::Probe, String> {
	crate::Gate::Check::Surface::Template_Check::Cache_Probe(Root)
}

/// Record a passing template-check outcome.
pub fn Template_Check_Cache_Record(Root: &std::path::Path) -> bool {
	crate::Gate::Check::Surface::Template_Check::Cache_Record(Root)
}

/// Evict a recorded template-check outcome.
pub fn Template_Check_Cache_Invalidate(Root: &std::path::Path) -> bool {
	crate::Gate::Check::Surface::Template_Check::Cache_Invalidate(Root)
}

/// Complete declared inputs of the profile-matrix check.
pub fn Profile_Matrix_Check_Inputs() -> &'static [&'static str] {
	crate::Gate::Check::Surface::Profile_Matrix_Check::Declared_Inputs()
}

/// Complete semantic input digest of the profile-matrix check.
pub fn Profile_Matrix_Check_Input_Digest(Root: &std::path::Path) -> String {
	crate::Gate::Check::Surface::Profile_Matrix_Check::Input_Digest(Root)
}

/// Probe the cached profile-matrix outcome.
pub fn Profile_Matrix_Check_Cache_Probe(
	Root: &std::path::Path,
) -> Result<Hosted::Stage::Cache::Probe, String> {
	crate::Gate::Check::Surface::Profile_Matrix_Check::Cache_Probe(Root)
}

/// Record a passing profile-matrix outcome.
pub fn Profile_Matrix_Check_Cache_Record(Root: &std::path::Path) -> bool {
	crate::Gate::Check::Surface::Profile_Matrix_Check::Cache_Record(Root)
}

/// Evict a recorded profile-matrix outcome.
pub fn Profile_Matrix_Check_Cache_Invalidate(Root: &std::path::Path) -> bool {
	crate::Gate::Check::Surface::Profile_Matrix_Check::Cache_Invalidate(Root)
}

/// Complete declared inputs of the variant-coverage check.
pub fn Variant_Coverage_Check_Inputs() -> &'static [&'static str] {
	crate::Gate::Check::Surface::Variant_Coverage_Check::Declared_Inputs()
}

/// Complete semantic input digest of the variant-coverage check.
pub fn Variant_Coverage_Check_Input_Digest(Root: &std::path::Path) -> String {
	crate::Gate::Check::Surface::Variant_Coverage_Check::Input_Digest(Root)
}

/// Probe the cached variant-coverage outcome.
pub fn Variant_Coverage_Check_Cache_Probe(
	Root: &std::path::Path,
) -> Result<Hosted::Stage::Cache::Probe, String> {
	crate::Gate::Check::Surface::Variant_Coverage_Check::Cache_Probe(Root)
}

/// Record a passing variant-coverage outcome.
pub fn Variant_Coverage_Check_Cache_Record(Root: &std::path::Path) -> bool {
	crate::Gate::Check::Surface::Variant_Coverage_Check::Cache_Record(Root)
}

/// Evict a recorded variant-coverage outcome.
pub fn Variant_Coverage_Check_Cache_Invalidate(Root: &std::path::Path) -> bool {
	crate::Gate::Check::Surface::Variant_Coverage_Check::Cache_Invalidate(Root)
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
			Name:"Services_Parity",

			Description:"Authored Services manifest and committed Services.d.ts agree",

			Needs_Root:false,

			Inputs:inputs!(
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

			Inputs:Generation_Registry_Inputs(),

			Cache:true,

			Run:Run_Generation_Registry_Check,
		},
		Check {
			Name:"GenerationCollisionCheck",

			Description:"One producer per generation output path or section",

			Needs_Root:false,

			Inputs:inputs!(
				"Element/Maintain/Configuration/Source/Gate/Generation.rs",

				"Element/Maintain/Configuration/Source/Gate/Generation/Check/Generation_Collision_Check.rs",

				"Element/Maintain/Configuration/Source/Gate/Generation/At/Generation_Collision_Check_At.rs",

				"Element/Maintain/Configuration/Source/Registry.rs",

				"Element/Maintain/GeneratorRegistry/Source",

				"Element/Maintain/Configuration/Source/Registry",
			),

			Cache:true,

			Run:Run_Generation_Collision_Check,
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
				];

				Declared
			},

			Cache:true,

			Run:Run_Knowledge_DCE_Services_Check,
		},
		Check {
			Name:"KnowledgeDCEProfileCheck",

			Description:"Typed profile decisions equal the build host resolver",

			Needs_Root:false,

			Inputs:inputs!(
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
				"Element/Maintain/Configuration/Source/Gate/Check/Surface/Structural_Integrity_Check.rs",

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
		crate::Gate::Check::State::Connective_Fold::Fn().expect("connective_fold");
	}

	#[test]
	fn factory_manifest() {
		crate::Gate::Check::State::Factory_Manifest::Fn().expect("factory_manifest");
	}

	#[test]
	fn cfg_round_trip() {
		crate::Gate::Check::State::Cfg_Round_Trip::Fn().expect("cfg_round_trip");
	}

	#[test]
	fn provider_qualified() {
		crate::Gate::Check::State::Provider_Qualified::Fn().expect("provider_qualified");
	}

	#[test]
	fn report_message() {
		crate::Gate::Check::State::Report_Message::Fn().expect("report_message");
	}

	#[test]
	fn pulse_ring() {
		crate::Gate::Check::State::Pulse_Ring::Fn().expect("pulse_ring");
	}

	#[test]
	fn error_declarations() {
		crate::Gate::Check::State::Error_Declarations::Fn().expect("error_declarations");
	}

	#[test]
	fn connective_round_trip() {
		crate::Gate::Check::Contract::Connective_Round_Trip::Fn().expect("connective_round_trip");
	}

	#[test]
	fn cell_round_trip() {
		crate::Gate::Check::Contract::Cell_Round_Trip::Fn().expect("cell_round_trip");
	}

	#[test]
	fn activation_round_trip() {
		crate::Gate::Check::Contract::Activation_Round_Trip::Fn().expect("activation_round_trip");
	}

	#[test]
	fn build_round_trip() {
		crate::Gate::Check::Contract::Build_Round_Trip::Fn().expect("build_round_trip");
	}

	#[test]
	fn composite_pure() {
		crate::Gate::Check::Contract::Composite_Pure::Fn().expect("composite_pure");
	}

	#[test]
	fn report_words() {
		crate::Gate::Check::Contract::Report_Words::Fn().expect("report_words");
	}

	#[test]
	fn pulse_watch_span() {
		crate::Gate::Check::State::Pulse_Watch_Span::Fn().expect("pulse_watch_span");
	}

	#[test]
	fn store_digest() {
		crate::Gate::Check::State::Store_Digest::Fn().expect("store_digest");
	}

	#[test]
	fn declarations() {
		crate::Gate::Check::Contract::Declarations::Fn().expect("declarations");
	}

	#[test]
	fn store_emit() {
		crate::Gate::Check::Contract::Store_Emit::Fn().expect("store_emit");
	}

	#[test]
	fn cfg_check_lines() {
		crate::Gate::Check::Contract::Cfg_Check_Lines::Fn().expect("cfg_check_lines");
	}

	#[test]
	fn assembly_round_trip() {
		crate::Gate::Check::Contract::Assembly_Round_Trip::Fn().expect("assembly_round_trip");
	}

	#[test]
	fn report_error_line() {
		crate::Gate::Check::Contract::Report_Error_Line::Fn().expect("report_error_line");
	}

	#[test]
	fn factory_local() {
		crate::Gate::Check::Surface::Factory_Local::Fn().expect("factory_local");
	}
}

use ::GeneratorRegistry::Input::Declare_Digest::Fn as Declare_Digest;
use ::GeneratorRegistry::Input::Declare_File::Fn as Declare_File;
use ::GeneratorRegistry::Input::Input_Declaration::Struct as Input_Declaration;
