//! # Build::Driver::Integrality: every registered generator, domain, gate and validator is reachable from the normal build
//!
//! ## Contract
//!
//! - `Fn(&Path) -> Result<(), String>`: static, read-only check run as the
//!   `Integrality` stage of `Build::Pipeline` (so every non-dry-run `Maintain
//!   Build` and `Maintain Regenerate` runs it) that fails when a registered
//!   producer or gate is no longer reachable from the normal build graph. It
//!   reads the shared DAG owner and gate sources at compile time
//!   (`include_str!`), so the check is a ratchet on the wiring itself, not a
//!   second registry.
//! - `MUST` verify each link of the graph:
//!   - `Build::Pipeline` (reached by `Build::Driver::Derive::Fn` and
//!     `Regenerate::Run::Fn`) still calls `Build::Order::Check`,
//!     `Facts::Ensure::Auto_Gated`, `Codegen::Engine::All::Fn::Fn`,
//!     `Derivation::Catalog::All()` + `(Entry.Emit)`,
//!     `StateAuthority::Publish`, `Registry::Projection::Publish`,
//!     `Build::Driver::Integrality::Fn` and `Gate::Fn()`;
//!   - section 2 compares the typed `Registry::Codegen::Verbs::Fn()` rows
//!     against `Codegen::Engine::All::Operations::Const`: every operation row
//!     (`Operation_Order: Some`) appears there with the same enum, every
//!     non-operation row (`Operation_Order: None`) carries a non-empty
//!     `Non_Operation` classification (currently `Reconcile` and `Profiles`)
//!     and is absent from the build order, every operation names a declared
//!     verb row with the same enum and no name repeats, and both lists are
//!     non-empty;
//!   - `Gate::Fn` still calls `Codegen_Check::Fn`, `Template_Check::Fn` and
//!     `Gate::Derivation::Fn`, names the committed `MountainEffectClaimsCheck`,
//!     `TrackModelCheck` and `TypeScriptValidity` outcomes, the
//!     `Services_Parity` outcome and the four generation checks
//!     (`GenerationRegistryCheck`, `GenerationCollisionCheck`,
//!     `GenerationSpliceCheck`, `GenerationProvenanceCheck`);
//!   - `Gate::Derivation::Fn` still calls `Validation_Harness_Check`, and
//!     `Validation_Harness_Check` still runs `Validate::Run_Gated`; the
//!     registered `derivations` validator still owns `Catalog::Validate`,
//!     `Catalog::Ledger_Findings` and the certificate/profile-matrix checks,
//!     and the `service-graph` and `environment-registry` validators stay
//!     registered (their raw-read owner `Build_Environment_Read_Check` is a
//!     named `Gate::Fn` row); `TemplateCheck` still reaches
//!     `Template::Profiles::Project::Fn` → `Template::Profiles::Validate::Fn`,
//!     so the folded preset/icon/Cargo-profile checks stay gated;
//!   - `Validate::Run_Gated` / `Validate::Run` still iterate
//!     `Validate::Registry::All()`, and the registry still exposes `All()`.
//! - `MUST` name every missing link in the error (mechanism: `Problems` is
//!   collected and joined, never short-circuited).
//! - `MUST NOT` write or derive any artifact; the gate harness owns semantic
//!   freshness, this owns reachability.
//!
//! ## Limits
//!
//! - Other sections are source-text reachability, not a call-graph proof: a
//!   call guarded by a false constant still counts as present. Section 2 is a
//!   typed comparison of the one `VerbTable` owner rows and
//!   `Operations::Const`; semantic correctness stays with the gate rows and
//!   validators the hook runs.
//! - Because: a generator, derivation or gate that exists in a registry but is
//!   not reached by the ordinary build is a manual step in disguise.

/// Verify the normal build graph reaches every registered producer and gate.
///
/// # Errors
///
/// Returns one line per missing reachability link.
pub fn Fn(_LandRoot: &Path) -> Result<(), String> {
	let mut Problems: Vec<String> = Vec::new();

	// 1. The one stage DAG (`Build::Pipeline`) reaches each stage.
	let Hook = include_str!("../Pipeline.rs");

	for (Needle, Missing) in [
		(
			"Facts::Ensure::Auto_Gated(",
			"the Rest fact snapshot is not ensured before derivation",
		),
		(
			"Build::Order::Check(",
			"build-stage ordering/dependency validation is not reached before emit",
		),
		(
			"Codegen::Engine::All::Fn::Fn(",
			"`Codegen::Engine::All` generators are not reached from the build",
		),
		(
			"Catalog::All()",
			"`Derivation::Catalog::All` domains are not reached from the build",
		),
		("(Entry.Emit)(", "catalog domains are not emitted by the build"),
		(
			"StateAuthority::Publish(",
			"derived StateAuthority rows are not published to the redb store (`Target/Knowledge.redb`)",
		),
		(
			"Registry::Projection::Publish(",
			"derived generation-registry rows are not published to the redb store (`Target/Knowledge.redb`)",
		),
		(
			"Integrality::Fn(",
			"the build-integrality check itself is not reached from the build",
		),
		(
			"crate::Gate::Fn()",
			"the gate harness and `Validate` registry are not reached from the build",
		),
	] {
		if !Hook.contains(Needle) {
			Problems.push(format!(
				"Build::Pipeline no longer reaches `{Needle}`: {Missing}"
			));
		}
	}

	// 2. Every typed codegen verb row is an operation in
	//    `All::Operations::Const` or a classified non-operation.
	let Verbs = crate::Registry::Codegen::Verbs::Fn();

	let Operations = &*crate::Codegen::Engine::All::Operations::Const;

	if Verbs.is_empty() {
		Problems.push(String::from(
			"Registry::Codegen::Verbs::Fn returned no verb rows; the codegen verb table is empty",
		));
	}

	if Operations.is_empty() {
		Problems.push(String::from(
			"Codegen::Engine::All::Operations::Const returned no operations; the build runs no codegen verb",
		));
	}

	for Row in Verbs {
		if let Some(Order) = Row.Operation_Order {
			if !Operations
				.iter()
				.any(|(Name, Operation)| {
					*Name == Row.Name && *Operation == Row.Enum
				})
			{
				Problems.push(format!(
					"codegen verb `{}` is an operation (Operation_Order {Order}) in Registry::Codegen::Verbs::Fn but absent from Codegen::Engine::All::Operations::Const, so no build runs it",
					Row.Name
				));
			}
		} else if Row.Non_Operation.trim().is_empty() {
			Problems.push(format!(
				"codegen verb `{}` has no Operation_Order and no Non_Operation classification, so it is neither a build operation nor a classified non-operation",
				Row.Name
			));
		} else if Operations.iter().any(|(Name, _)| *Name == Row.Name) {
			Problems.push(format!(
				"codegen verb `{}` is a classified non-operation but appears in Codegen::Engine::All::Operations::Const, so the build runs a verb that emits nothing",
				Row.Name
			));
		}
	}

	let mut Seen: Vec<&'static str> = Vec::new();

	for &(Name, Operation) in Operations.iter() {
		match Verbs.iter().find(|Row| Row.Name == Name) {
			Some(Row) if Row.Enum != Operation => Problems.push(format!(
				"Codegen::Engine::All::Operations::Const names `{Name}` with enum `{Operation:?}`, which does not match its Registry::Codegen::Verbs::Fn row enum `{:?}`",
				Row.Enum
			)),

			Some(Row) if Row.Operation_Order.is_none() => Problems.push(format!(
				"Codegen::Engine::All::Operations::Const lists `{Name}`, which is a classified non-operation in Registry::Codegen::Verbs::Fn"
			)),

			Some(_) => {},

			None => Problems.push(format!(
				"Codegen::Engine::All::Operations::Const names `{Name}`, which is not a Registry::Codegen::Verbs::Fn row"
			)),
		};

		if Seen.iter().any(|Each| *Each == Name) {
			Problems.push(format!(
				"Codegen::Engine::All::Operations::Const lists `{Name}` more than once"
			));
		}

		Seen.push(Name);
	}

	// 3. The gate harness reaches the bounded Gate::Checks table, the codegen
	// and template checks, the named gate checks and the derivation rows.
	let Gate_Source = include_str!("../../Gate.rs");

	let Gate_Checks_Source = include_str!("../../Gate/Checks.rs");

	let Gate_Incremental_Source = include_str!("../../Gate/Incremental.rs");

	for (Needle, Source, Missing) in [
		(
			"crate::Gate::Incremental::Run_All(",
			Gate_Source,
			"the gate harness does not run the bounded incremental check runner",
		),
		(
			"crate::Gate::Checks::All()",
			Gate_Incremental_Source,
			"the bounded Gate::Checks table is not reached by the gate harness",
		),
		(
			"crate::Registry::Derivation::Gates::Fn()",
			Gate_Incremental_Source,
			"the derivation catalog, generation ledger and `Validate` harness are not gated",
		),
		(
			"Codegen_Check::Fn",
			Gate_Checks_Source,
			"codegen freshness (`Maintain Codegen --Check`) is not gated",
		),
		(
			"Template_Check::Fn",
			Gate_Checks_Source,
			"template/profile freshness (including the `Profiles` codegen verb) is not gated",
		),
		(
			"Name:\"TrackModelCheck\"",
			Gate_Checks_Source,
			"the committed TrackModel freshness gate is not wired into Gate::Fn",
		),
		(
			"Name:\"TypeScriptValidity\"",
			Gate_Checks_Source,
			"generated TypeScript validity is not wired into Gate::Fn",
		),
		(
			"Name:\"Services_Parity\"",
			Gate_Checks_Source,
			"the Services manifest parity gate is not wired into Gate::Fn",
		),
		(
			"Name:\"BuildEnvReadCheck\"",
			Gate_Checks_Source,
			"the raw environment-read ratchet owner is not wired into Gate::Fn",
		),
		(
			"Name:\"GenerationRegistryCheck\"",
			Gate_Checks_Source,
			"the generation registry check is not wired into Gate::Fn",
		),
		(
			"Name:\"GenerationCollisionCheck\"",
			Gate_Checks_Source,
			"the generation output-collision check is not wired into Gate::Fn",
		),
		(
			"Name:\"GenerationSpliceCheck\"",
			Gate_Checks_Source,
			"the generation splice allowlist check is not wired into Gate::Fn",
		),
		(
			"Name:\"GenerationProvenanceCheck\"",
			Gate_Checks_Source,
			"the generated-output provenance banner check is not wired into Gate::Fn",
		),
	] {
		if !Source.contains(Needle) {
			Problems.push(format!(
				"Gate::Fn no longer reaches `{Needle}`: {Missing}"
			));
		}
	}

	// 4. The derivation rows reach the validator harness, and the registered
	//    `derivations` validator still owns the catalog and generation ledger.
	let Derivation_Gate = include_str!("../../Gate/Derivation.rs");

	for (Needle, Missing) in [
		("Validation_Harness_Check", "the `Validate` registry is not gated"),
		(
			"crate::Validate::Run_Gated(",
			"the `Validate` registry is not run through its gated entry",
		),
	] {
		if !Derivation_Gate.contains(Needle) {
			Problems.push(format!(
				"Gate::Derivation::Fn no longer reaches `{Needle}`: {Missing}"
			));
		}
	}

	let Derivations_Validator =
		include_str!("../../Validate/Check/Derivations.rs");

	for (Needle, Missing) in [
		(
			"Catalog::Validate()",
			"the `derivations` validator no longer checks catalog structure",
		),
		(
			"Catalog::Ledger_Findings(",
			"the `derivations` validator no longer checks generation-ledger correspondence",
		),
	] {
		if !Derivations_Validator.contains(Needle) {
			Problems.push(format!(
				"Validate::Check::Derivations no longer reaches `{Needle}`: {Missing}"
			));
		}
	}

	// 5. The folded profile-source checks stay reachable from TemplateCheck.
	let Template_Check =
		include_str!("../../Gate/Check/Surface/Template_Check.rs");

	if !Template_Check.contains("Template::Run::Fn::Fn(") {
		Problems.push(String::from(
			"TemplateCheck no longer runs the shared template projection, so the folded profile-source checks are not gated",
		));
	}

	let Template_Run = include_str!("../../Template/Run/Fn.rs");

	if !Template_Run.contains("Template::Profiles::Project::Fn(") {
		Problems.push(String::from(
			"Template::Run::Fn no longer reaches Template::Profiles::Project::Fn, so the folded profile-source checks are not gated",
		));
	}

	let Template_Project = include_str!("../../Template/Profiles/Project.rs");

	if !Template_Project.contains("Validate::Fn(") {
		Problems.push(String::from(
			"Template::Profiles::Project no longer runs Template::Profiles::Validate::Fn, so the preset/icon checks are not gated",
		));
	}

	let Template_Profiles_Validate =
		include_str!("../../Template/Profiles/Validate.rs");

	for Needle in ["Validate_Source_Tables(", "Validate_Cargo_Profile("] {
		if !Template_Profiles_Validate.contains(Needle) {
			Problems.push(format!(
				"Template::Profiles::Validate no longer reaches `{Needle}`, so a folded profile-source check was lost"
			));
		}
	}

	let Registry_Validators_Source =
		include_str!("../../Registry/Validators.rs");

	for (Needle, Missing) in [
		(
			"crate::Validate::Check::Derivations::Run",
			"the `derivations` validator (catalog, ledger, certificates, matrix) is not registered",
		),
		(
			"crate::Validate::Registry::Service_Graph",
			"the `service-graph` validator is not registered",
		),
		(
			"crate::Validate::Check::Environment_Registry::Run",
			"the `environment-registry` validator (registry rows and raw-read baseline report) is not registered",
		),
	] {
		if !Registry_Validators_Source.contains(Needle) {
			Problems.push(format!(
				"Registry::Validators::Fn no longer contains `{Needle}`: {Missing}"
			));
		}
	}

	// 6. The gated entry iterates the one validator registry.
	let Validate_Source = include_str!("../../Validate.rs");

	if !Validate_Source.contains("Registry::All()") {
		Problems.push(String::from(
			"Validate::Run no longer iterates Validate::Registry::All(), so registered validators are not reached by the build gate",
		));
	}

	if !include_str!("../../Validate/Registry.rs").contains("pub fn All()") {
		Problems.push(String::from(
			"Validate::Registry no longer exposes All(), so the validator registry is not reachable",
		));
	}

	// 7. The persisted FunctionalityRegistry Derived kind, its Maintain
	//    derivation domain, typed projections and validator coverage stay
	//    wired.
	let Store_Kinds = include_str!(
		"../../../../../../Substrate/Store/Source/Derived/Kind.rs"
	);

	let Store_Codec = include_str!(
		"../../../../../../Substrate/Store/Source/Derived/Codec.rs"
	);

	let Store_Schema = include_str!(
		"../../../../../../Substrate/Store/Source/Derived/Schema/All.rs"
	);

	let Store_Tabular = include_str!(
		"../../../../../../Substrate/Tabular/Source/Storage/Table/Derived/Declarations.rs"
	);

	let Store_Table = include_str!(
		"../../../../../../Substrate/Store/Source/Derived/Kind/Table.rs"
	);

	let Generator_Registry = concat!(
		include_str!(
			"../../../../GeneratorRegistry/Source/Generator/Generators.rs"
		),
		include_str!(
			"../../../../GeneratorRegistry/Source/Derivation/Derivations.rs"
		),
	);

	let Functionality_Derivation =
		include_str!("../../Derivation/Functionality.rs");

	let Functionality_Projection =
		include_str!("../../Derivation/Functionality/Projection.rs");

	let Functionality_Validator =
		include_str!("../../Validate/Check/Functionality_Registry.rs");

	for (Needle, Source, Missing) in [
		(
			"Tabular::Define_Derived_Kind_Table!(Kind_Rows)",
			Store_Kinds,
			"Store::Derived::Kind no longer generates from the one DerivedKind declaration",
		),
		(
			"pub fn All() -> [DerivedKindEnum; All_Count]",
			Store_Kinds,
			"Store::Derived::Kind::All no longer returns the generated DerivedKindEnum array",
		),
		(
			"Tabular::Define_Derived_Kind_Table!(Table_Rows)",
			Store_Table,
			"Store::Derived::Kind::Table no longer generates descriptors from the one DerivedKind declaration",
		),
		(
			"pub static Rows",
			Store_Table,
			"Store::Derived::Kind::Table no longer exposes the generated descriptor rows",
		),
		(
			"crate::Derived::Kind::Table::Rows",
			Store_Codec,
			"Store::Derived::Codec no longer resolves kind tags from the generated descriptor rows",
		),
		(
			"fn Kind_From_Tag",
			Store_Codec,
			"Store::Derived::Codec no longer decodes tags through Kind_From_Tag",
		),
		(
			"crate::Derived::Kind::Table::Declarations",
			Store_Schema,
			"Store::Derived::Schema::All no longer returns the generated schema declarations",
		),
		(
			"crate::Derived::Kind::Table::Rows",
			Store_Schema,
			"Store::Derived::Schema::All::Slot_Set no longer resolves slots from the generated descriptor rows",
		),
		(
			"FunctionalityRegistry {",
			Store_Tabular,
			"Tabular no longer declares the FunctionalityRegistry derived kind",
		),
		(
			"Table: \"DerivedFunctionalityRegistry\"",
			Store_Tabular,
			"Tabular no longer owns the DerivedFunctionalityRegistry table",
		),
		(
			"Tag: 24",
			Store_Tabular,
			"DerivedKind declaration no longer tags FunctionalityRegistry as 24",
		),
		(
			"Producer: \"Maintain.Functionality\"",
			Store_Tabular,
			"DerivedKind declaration no longer names Maintain.Functionality as the FunctionalityRegistry producer",
		),
		(
			"DerivedKindEnum::FunctionalityRegistry",
			Functionality_Derivation,
			"Derivation::Functionality no longer projects Kind::FunctionalityRegistry rows",
		),
		(
			"Store::Derived::Publish::Fn",
			Functionality_Derivation,
			"Derivation::Functionality no longer publishes through Store::Derived::Publish",
		),
		(
			"pub mod Projection",
			Functionality_Derivation,
			"Derivation::Functionality no longer owns its typed Rust/TS projections",
		),
		(
			"Hosted::Code::Pretty::Fn",
			Functionality_Projection,
			"Derivation::Functionality::Projection no longer renders Rust through quote!/Hosted::Code::Pretty",
		),
		(
			"Generator::Projection::TS_Container_Import",
			Functionality_Projection,
			"Derivation::Functionality::Projection no longer renders TypeScript through Generator::Projection",
		),
		(
			"Check_Derived_Rows",
			Functionality_Validator,
			"FunctionalityRegistryCheck no longer validates the persisted Derived rows",
		),
		(
			"Check_Persisted_Rows",
			Functionality_Validator,
			"FunctionalityRegistryCheck no longer compares persisted Derived rows",
		),
		(
			"Derivation::Functionality::Rows",
			Functionality_Validator,
			"FunctionalityRegistryCheck no longer derives the expected FunctionalityRegistry rows",
		),
	] {
		if !Source.contains(Needle) {
			Problems.push(format!("{Missing} (`{Needle}` not found)"));
		}
	}

	let Catalog_Entries =
		include_str!("../../Derivation/Catalog/Behavior/Product/Functionality.rs");

	for (Needle, Missing) in [
		(
			"ID: \"Maintain.Functionality\"",
			"Derivation::Catalog no longer registers the Maintain.Functionality behavior row",
		),
		(
			"Derivation::Functionality::Publish",
			"Derivation::Catalog Maintain.Functionality Emit no longer publishes Derived rows",
		),
		(
			"Derivation::Functionality::Domain",
			"Derivation::Catalog Maintain.Functionality no longer runs the typed domain",
		),
	] {
		if !Catalog_Entries.contains(Needle) {
			Problems.push(format!("{Missing} (`{Needle}` not found)"));
		}
	}

	let Functionality_Rows =
		Generator_Registry.matches("ID: \"Maintain.Functionality\"").count();

	if Functionality_Rows < 2 {
		Problems.push(format!(
			"GeneratorRegistry hierarchy registers Maintain.Functionality {Functionality_Rows} time(s); its Generators and Derivations rows are both required"
		));
	}

	if Problems.is_empty() {
		return Ok(());
	}

	Err(format!(
		"build integrality: {} problem(s): {}",
		Problems.len(),
		Problems.join("; ")
	))
}

use std::path::Path;
