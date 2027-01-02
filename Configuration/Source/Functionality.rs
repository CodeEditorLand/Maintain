//! # Maintain::Functionality: canonical functionality catalog projected from Maintain owners
//!
//! ## Contract
//!
//! - `Catalog` builds the ONE `FunctionalityRegistry` view over Maintain's
//!   functionality: every registered validator (`Registry::Validators::Fn`),
//!   derivation gate (`Registry::Derivation::Gates::Fn`), codegen verb
//!   (`Registry::Codegen::Verbs::Fn`), generator
//!   (`GeneratorRegistry::Generator::Generators::Fn`), derivation domain
//!   (`GeneratorRegistry::Derivation::Derivations::Fn`), verification-matrix row
//!   (`crate::VerificationMatrix::Rows`, the authored rows plus the generated
//!   validator and derivation-gate coverage rows) and matrix gap
//!   (`VerificationMatrix::Registry::Gaps`). No hand-maintained functionality
//!   table exists: every row is procedurally derived from the canonical owner
//!   tables and every duplicate identity is refused.
//! - Owner-table projections (one Functionality row per owner row, no hand
//!   tables): `Project_Features` (FeatureCore `Features()`/`Capabilities()`),
//!   `Project_Feature_Matrix` (FeatureMatrix fact-table counts),
//!   `Project_Codegen_Services` (CodegenServices registry rows),
//!   `Project_Services`/`Project_Service_Graph` (ServiceGraph/Rest service
//!   facts), `Project_Surface_Inventory`/`Project_Surface_Facts` (Store Surface
//!   inventory rows through `Rest::Fact::Surface::Schema::Convert` ->
//!   `Common::Surface::Inventory::Descriptors` ->
//!   `Common::Surface::Functionality::From_Rows`), `Project_Packages` (TS/Node
//!   package manifests and scripts) and `Project_Crates`
//!   (Element/Substrate/TelemetryStack Cargo manifests).
//! - `Validate` validates the projected registry; `Measure` returns the
//!   Container single-unit measurement
//!   (Count/Weight/Coverage/Fulfillment/Support_Score/Disabled); `Summary`
//!   renders the one-line measurement; `Project_TypeRegistry` projects every
//!   functionality to the canonical Ontology `TypeRegistry` (one
//!   classification, no parallel registry); `Catalog_From_Root` aggregates
//!   every projection and refuses duplicate identities.
//! - Build/Product/Element owners project their own rows through the shared
//!   `FunctionalitySeed` owner; this module is the Maintain-side projection
//!   only.
//!
//! ## Limits
//!
//! - In-memory projection only; persistence stays with Store::Derived and
//!   publication with the Maintain derivation graph.
//! - `Claims` is the one claim view over the same owner tables: every
//!   generator, derivation, validator, derivation gate, bounded gate check and
//!   verification row is a `Claim` Container row; duplicate `(Kind, Subject)`
//!   claims and unresolved generator/derivation gate anchors are refused.

pub mod Claims;

/// Builds the canonical functionality registry projected from Maintain owner
/// tables.
pub fn Catalog() -> Result<FunctionalityRegistry, String> {
	let mut Registry = FunctionalityRegistry::New();

	for Row in crate::Registry::Validators::Fn() {
		Register(
			&mut Registry,
			FunctionalitySeed::New(
				&format!("Validator:{}", Row.Name),
				Row.Name,
				FunctionalityFamily::Enum::Validator,
				FunctionalityPlane::Enum::Build,
				"Maintain",
				"Element/Maintain/Configuration/Source/Registry/Validators.rs",
			)
			.With_Primitive(FunctionalityPrimitive::Enum::Validator)
			.With_Generation(FunctionalityGeneration::Enum::Declared)
			.With_State(NoticeStatus::Enum::Implemented)
			.With_Evidence(Row.Description),
		)?;
	}

	for Row in crate::Registry::Derivation::Gates::Fn() {
		Register(
			&mut Registry,
			FunctionalitySeed::New(
				&format!("Gate:{}", Row.Name),
				Row.Name,
				FunctionalityFamily::Enum::Validator,
				FunctionalityPlane::Enum::Build,
				"Maintain",
				"Element/Maintain/Configuration/Source/Registry/Derivation/Gates.rs",
			)
			.With_Primitive(FunctionalityPrimitive::Enum::Gate)
			.With_Generation(FunctionalityGeneration::Enum::Declared)
			.With_State(NoticeStatus::Enum::Implemented)
			.With_Evidence(Row.Description),
		)?;
	}

	for Row in crate::Registry::Codegen::Verbs::Fn() {
		Register(
			&mut Registry,
			FunctionalitySeed::New(
				&format!("Codegen:{}", Row.Name),
				Row.Name,
				FunctionalityFamily::Enum::Compiler,
				FunctionalityPlane::Enum::Build,
				"Maintain",
				"Element/Maintain/Configuration/Source/Registry/Codegen/Table.rs",
			)
			.With_Primitive(FunctionalityPrimitive::Enum::Generator)
			.With_Generation(FunctionalityGeneration::Enum::Generated)
			.With_State(NoticeStatus::Enum::Implemented)
			.With_Evidence(Row.Description),
		)?;
	}

	for Row in Generators() {
		let Owner =
			if Row.Owner.trim().is_empty() { "Maintain" } else { Row.Owner };

		let Source = if Row.Source.trim().is_empty() {
			Row.Producer
		} else {
			Row.Source
		};

		Register(
			&mut Registry,
			FunctionalitySeed::New(
				&format!("Generator:{}", Row.ID),
				Row.ID,
				FunctionalityFamily::Enum::Generator,
				FunctionalityPlane::Enum::Build,
				Owner,
				Source,
			)
			.With_Primitive(FunctionalityPrimitive::Enum::Generator)
			.With_Generation(FunctionalityGeneration::Enum::Generated)
			.With_State(State_Of_Status(Row.Status))
			.With_Evidence(Row.Gate),
		)?;
	}

	for Row in crate::Gate::Checks::All() {
		Register(
			&mut Registry,
			FunctionalitySeed::New(
				&format!("Check:{}", Row.Name),
				Row.Name,
				FunctionalityFamily::Enum::Validator,
				FunctionalityPlane::Enum::Build,
				"Maintain",
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
			)
			.With_Primitive(FunctionalityPrimitive::Enum::Gate)
			.With_Generation(FunctionalityGeneration::Enum::Declared)
			.With_State(NoticeStatus::Enum::Implemented)
			.With_Evidence(Row.Description),
		)?;
	}

	for Row in Derivations() {
		Register(
			&mut Registry,
			FunctionalitySeed::New(
				&format!("Derivation:{}", Row.ID),
				Row.ID,
				FunctionalityFamily::Enum::Generator,
				FunctionalityPlane::Enum::Build,
				"Maintain",
				"Element/Maintain/GeneratorRegistry/Source/Derivation/Derivations.rs",
			)
			.With_Primitive(FunctionalityPrimitive::Enum::Projector)
			.With_Generation(FunctionalityGeneration::Enum::Derived)
			.With_State(NoticeStatus::Enum::Implemented)
			.With_Evidence(Row.Description),
		)?;
	}

	for Row in crate::VerificationMatrix::Rows() {
		Register(
			&mut Registry,
			FunctionalitySeed::New(
				&format!("Verification:{}", Row.ID),
				Row.ID,
				FunctionalityFamily::Enum::Test,
				FunctionalityPlane::Enum::Build,
				"Maintain",
				Row.Source,
			)
			.With_Primitive(FunctionalityPrimitive::Enum::Validator)
			.With_Generation(FunctionalityGeneration::Enum::Declared)
			.With_State(NoticeStatus::Enum::Implemented)
			.With_Evidence(Row.Statement),
		)?;
	}

	for Gap in Gaps() {
		let Source = if Gap.Module.trim().is_empty() {
			"Element/Maintain/VerificationMatrix/Source/Registry.rs"
		} else {
			Gap.Module
		};

		Register(
			&mut Registry,
			FunctionalitySeed::New(
				&format!("Gap:{}", Gap.ID),
				Gap.ID,
				FunctionalityFamily::Enum::Test,
				FunctionalityPlane::Enum::Build,
				"Maintain",
				Source,
			)
			.With_Primitive(FunctionalityPrimitive::Enum::Validator)
			.With_Generation(FunctionalityGeneration::Enum::Declared)
			.With_State(NoticeStatus::Enum::Missing)
			.With_Evidence(Gap.Reason),
		)?;
	}

	Ok(Registry)
}

/// Projects the FeatureCore feature and capability registry rows.
pub fn Project_Features() -> Result<Vec<Functionality>, String> {
	let mut Out: Vec<Functionality> = Vec::new();

	for Row in ::FeatureCore::Registry::Feature::Features::Fn() {
		let Owner =
			if Row.Owner.trim().is_empty() { "Maintain" } else { Row.Owner };

		let Source = if Row.Provenance.trim().is_empty() {
			"Element/Maintain/FeatureCore/Source/Registry.rs"
		} else {
			Row.Provenance
		};

		Out.push(
			FunctionalitySeed::New(
				&format!("Feature:{}", Row.ID),
				Row.ID,
				FunctionalityFamily::Enum::Extension,
				FunctionalityPlane::Enum::Build,
				Owner,
				Source,
			)
			.With_Primitive(FunctionalityPrimitive::Enum::Container)
			.With_Generation(FunctionalityGeneration::Enum::Declared)
			.With_State(NoticeStatus::Enum::Implemented)
			.With_Evidence(Row.Summary)
			.Into_Functionality(),
		);
	}

	for Row in ::FeatureCore::Registry::Capability::Capabilities::Fn() {
		Out.push(
			FunctionalitySeed::New(
				&format!("Capability:{}", Row.Name),
				Row.Name,
				FunctionalityFamily::Enum::Policy,
				FunctionalityPlane::Enum::Build,
				"Maintain",
				"Element/Maintain/FeatureCore/Source/Registry.rs",
			)
			.With_Primitive(FunctionalityPrimitive::Enum::Validator)
			.With_Generation(FunctionalityGeneration::Enum::Declared)
			.With_State(NoticeStatus::Enum::Implemented)
			.With_Evidence(Row.Summary)
			.Into_Functionality(),
		);
	}

	Ok(Out)
}

/// Projects the FeatureMatrix fact-table count rows (one row per Rest fact
/// family).
pub fn Project_Feature_Matrix(
	Root: &Path,
) -> Result<Vec<Functionality>, String> {
	let Knowledge = Read_Fact_Matrix(Root)?;

	let mut Out: Vec<Functionality> = Vec::new();

	for (Table, Count) in Knowledge.Counts.iter() {
		let State = if *Count == 0 {
			NoticeStatus::Enum::Missing
		} else {
			NoticeStatus::Enum::Implemented
		};

		let Weight = if *Count == 0 {
			1
		} else {
			(*Count).min(u32::MAX as usize) as u32
		};

		Out.push(
			FunctionalitySeed::New(
				&format!("FactTable:{}", Table),
				Table,
				FunctionalityFamily::Enum::Store,
				FunctionalityPlane::Enum::Build,
				"Rest",
				Common::Profile::Layout::Build::StoreFile::Const,
			)
			.With_Primitive(FunctionalityPrimitive::Enum::Store)
			.With_Generation(FunctionalityGeneration::Enum::Derived)
			.With_State(State)
			.With_Weight(Weight)
			.With_Evidence(&format!("rows={Count}"))
			.Into_Functionality(),
		);
	}

	Ok(Out)
}

/// Projects ServiceGraph/Rest service fact rows to functionality rows.
pub fn Project_Services(
	Services: &[::Store::Contract::Service::Type],
) -> Result<Vec<Functionality>, String> {
	let mut Out: Vec<Functionality> = Vec::new();

	for Row in Services {
		let ID = if Row.ID.trim().is_empty() {
			Row.Symbol.clone()
		} else {
			Row.ID.clone()
		};

		if ID.trim().is_empty() {
			return Err(String::from("service row has neither ID nor Symbol"));
		}

		let Name = if Row.Symbol.trim().is_empty() {
			ID.clone()
		} else {
			Row.Symbol.clone()
		};

		let Source = if Row.Module.trim().is_empty() {
			"Element/Rest/Configuration/Source/Fact/Service"
		} else {
			Row.Module.as_str()
		};

		let Weight =
			(Row.Dependents.min(u32::MAX as usize) as u32).saturating_add(1);

		Out.push(
			FunctionalitySeed::New(
				&format!("Service:{}", ID),
				&Name,
				FunctionalityFamily::Enum::Service,
				FunctionalityPlane::Enum::Product,
				"VSCode",
				Source,
			)
			.With_Primitive(FunctionalityPrimitive::Enum::Container)
			.With_Generation(FunctionalityGeneration::Enum::Derived)
			.With_State(NoticeStatus::Enum::Implemented)
			.With_Weight(Weight)
			.With_Evidence(&format!("id={};side={}", Row.ID, Row.Side))
			.Into_Functionality(),
		);
	}

	Ok(Out)
}

/// Reads the ServiceGraph service facts and projects them to functionality
/// rows.
pub fn Project_Service_Graph(
	Root: &Path,
) -> Result<Vec<Functionality>, String> {
	let (Services, _Consumers) = ::ServiceGraph::Facts::Fn(Root)?;

	Project_Services(&Services)
}

/// Projects Store Surface inventory rows through the canonical Surface
/// inventory and Surface functionality owners.
pub fn Project_Surface_Inventory(
	Rows: &[::Store::Inventory::Surface::Type],
) -> Result<Vec<Functionality>, String> {
	let Canonical = ::Rest::Fact::Surface::Schema::Convert(Rows);

	let Descriptors = ::Common::Surface::Inventory::Descriptors(&Canonical);

	Ok(::Common::Surface::Functionality::From_Rows(&Descriptors))
}

/// Reads the Rest Surface fact table from the store and projects it to
/// functionality rows.
pub fn Project_Surface_Facts(
	Root: &Path,
) -> Result<Vec<Functionality>, String> {
	let StorePath =
		Root.join(::Common::Profile::Layout::Build::StoreFile::Const);

	let Rows: Vec<::Store::Inventory::Surface::Type> =
		::Generator::Fact::Read::Fn(
			&StorePath,
			"surfaces",
			::Store::Inventory::Surface::Read,
		)?;

	Project_Surface_Inventory(&Rows)
}

/// Projects CodegenServices registry rows (the Sky bridge service bag keys).
pub fn Project_Codegen_Services() -> Result<Vec<Functionality>, String> {
	let Manifest = ::CodegenServices::Services::Record::Manifest::Fn::Fn();

	let Rows = ::CodegenServices::Services::Registry::Rows::Fn(&Manifest)?;

	let mut Out: Vec<Functionality> = Vec::new();

	for Row in Rows {
		let Source = if Row.Module.trim().is_empty() {
			"Element/Maintain/CodegenServices/Source/Services/Record/Manifest.rs"
		} else {
			Row.Module.as_str()
		};

		Out.push(
			FunctionalitySeed::New(
				&format!("ServiceBagKey:{}", Row.Key),
				&Row.Key,
				FunctionalityFamily::Enum::Service,
				FunctionalityPlane::Enum::Build,
				"Sky",
				Source,
			)
			.With_Primitive(FunctionalityPrimitive::Enum::Container)
			.With_Generation(FunctionalityGeneration::Enum::Declared)
			.With_State(NoticeStatus::Enum::Implemented)
			.With_Evidence(&format!(
				"identifier={};service={}",
				Row.Identifier, Row.ServiceID
			))
			.Into_Functionality(),
		);
	}

	Ok(Out)
}

/// Projects the root and Element TS/Node package manifests and their scripts to
/// functionality rows.
pub fn Project_Packages(Root: &Path) -> Result<Vec<Functionality>, String> {
	let mut Manifests: Vec<std::path::PathBuf> = Vec::new();

	let Root_Manifest = Root.join("package.json");

	if Root_Manifest.is_file() {
		Manifests.push(Root_Manifest);
	}

	let Element = Root.join("Element");

	if Element.is_dir() {
		let Entries = fs::read_dir(&Element).map_err(|Why| {
			format!("cannot read `{}`: {Why}", Element.display())
		})?;

		let mut Child_Manifests: Vec<std::path::PathBuf> = Vec::new();

		for Entry in Entries {
			let Ok(Entry) = Entry else {
				continue;
			};

			let Candidate = Entry.path().join("package.json");

			if Candidate.is_file() {
				Child_Manifests.push(Candidate);
			}
		}

		Child_Manifests.sort();

		Manifests.extend(Child_Manifests);
	}

	let mut Out: Vec<Functionality> = Vec::new();

	for Manifest_Path in Manifests {
		let Relative = Manifest_Path
			.strip_prefix(Root)
			.unwrap_or(&Manifest_Path)
			.to_string_lossy()
			.replace('\\', "/");

		let Text = fs::read_to_string(&Manifest_Path).map_err(|Why| {
			format!("cannot read `{}`: {Why}", Manifest_Path.display())
		})?;

		let Value: serde_json::Value = serde_json::from_str(&Text)
			.map_err(|Why| format!("cannot parse `{Relative}`: {Why}"))?;

		let Name = Value
			.get("name")
			.and_then(serde_json::Value::as_str)
			.unwrap_or("")
			.to_string();

		let Package_Name =
			if Name.trim().is_empty() { Relative.clone() } else { Name };

		let Version = Value
			.get("version")
			.and_then(serde_json::Value::as_str)
			.unwrap_or("");

		Out.push(
			FunctionalitySeed::New(
				&format!("Package:{}", Package_Name),
				&Package_Name,
				FunctionalityFamily::Enum::Component,
				FunctionalityPlane::Enum::Product,
				&Package_Name,
				&Relative,
			)
			.With_Primitive(FunctionalityPrimitive::Enum::Container)
			.With_Generation(FunctionalityGeneration::Enum::Declared)
			.With_State(NoticeStatus::Enum::Implemented)
			.With_Evidence(&format!("version={Version}"))
			.Into_Functionality(),
		);

		if let Some(Scripts) =
			Value.get("scripts").and_then(serde_json::Value::as_object)
		{
			for (Script, Command) in Scripts {
				let Family = Family_Of_Script(Script);

				let Plane = if matches!(
					Family,
					FunctionalityFamily::Enum::Build
						| FunctionalityFamily::Enum::Test
				) {
					FunctionalityPlane::Enum::Build
				} else {
					FunctionalityPlane::Enum::Product
				};

				let Evidence = Command.as_str().unwrap_or("");

				Out.push(
					FunctionalitySeed::New(
						&format!("Script:{}:{}", Package_Name, Script),
						Script,
						Family,
						Plane,
						&Package_Name,
						&format!("{Relative}#scripts.{Script}"),
					)
					.With_Primitive(FunctionalityPrimitive::Enum::Container)
					.With_Generation(FunctionalityGeneration::Enum::Declared)
					.With_State(NoticeStatus::Enum::Implemented)
					.With_Evidence(Evidence)
					.Into_Functionality(),
				);
			}
		}
	}

	Ok(Out)
}

/// Projects Element, Substrate and TelemetryStack Cargo manifests to crate
/// functionality rows.
pub fn Project_Crates(Root: &Path) -> Result<Vec<Functionality>, String> {
	let mut Out: Vec<Functionality> = Vec::new();

	for Group in ["Element", "Substrate", "TelemetryStack"] {
		let Directory = Root.join(Group);

		if !Directory.is_dir() {
			continue;
		}

		let Entries = fs::read_dir(&Directory).map_err(|Why| {
			format!("cannot read `{}`: {Why}", Directory.display())
		})?;

		let mut Manifests: Vec<std::path::PathBuf> = Vec::new();

		for Entry in Entries {
			let Ok(Entry) = Entry else {
				continue;
			};

			let Candidate = Entry.path().join("Cargo.toml");

			if Candidate.is_file() {
				Manifests.push(Candidate);
			}
		}

		Manifests.sort();

		for Manifest_Path in Manifests {
			let Relative = Manifest_Path
				.strip_prefix(Root)
				.unwrap_or(&Manifest_Path)
				.to_string_lossy()
				.replace('\\', "/");

			let Text = fs::read_to_string(&Manifest_Path).map_err(|Why| {
				format!("cannot read `{}`: {Why}", Manifest_Path.display())
			})?;

			let Value: toml::Value = toml::from_str(&Text)
				.map_err(|Why| format!("cannot parse `{Relative}`: {Why}"))?;

			let Name = Value
				.get("package")
				.and_then(|Each| Each.get("name"))
				.and_then(toml::Value::as_str)
				.unwrap_or("")
				.to_string();

			if Name.trim().is_empty() {
				continue;
			}

			let Plane = match Group {
				"Substrate" => FunctionalityPlane::Enum::Substrate,

				"TelemetryStack" => FunctionalityPlane::Enum::Crate,

				_ => FunctionalityPlane::Enum::Element,
			};

			Out.push(
				FunctionalitySeed::New(
					&format!("Crate:{}", Name),
					&Name,
					FunctionalityFamily::Enum::Component,
					Plane,
					&Name,
					&Relative,
				)
				.With_Primitive(FunctionalityPrimitive::Enum::Container)
				.With_Generation(FunctionalityGeneration::Enum::Declared)
				.With_State(NoticeStatus::Enum::Implemented)
				.With_Evidence(&format!("group={Group}"))
				.Into_Functionality(),
			);
		}
	}

	Ok(Out)
}

/// Aggregates every projection into the one registry, refusing duplicate
/// identities.
pub fn Catalog_From_Root(Root: &Path) -> Result<FunctionalityRegistry, String> {
	let mut Registry = Catalog()?;

	Register_Rows(&mut Registry, Project_Features()?)?;

	Register_Rows(&mut Registry, Project_Feature_Matrix(Root)?)?;

	Register_Rows(&mut Registry, Project_Codegen_Services()?)?;

	Register_Rows(&mut Registry, Project_Packages(Root)?)?;

	Register_Rows(&mut Registry, Project_Crates(Root)?)?;

	let StorePath =
		Root.join(::Common::Profile::Layout::Build::StoreFile::Const);

	if StorePath.is_file() {
		Register_Rows(&mut Registry, Project_Service_Graph(Root)?)?;

		Register_Rows(&mut Registry, Project_Surface_Facts(Root)?)?;
	}

	Ok(Registry)
}

/// Validates the projected functionality registry.
pub fn Validate() -> Result<(), String> { Catalog()?.Validate() }

/// Measures the projected functionality registry in Container units.
pub fn Measure() -> ContainerMeasure {
	match Catalog() {
		Ok(Registry) => Registry.Measure(),

		Err(_) => ContainerMeasure::default(),
	}
}

/// Renders the one-line Container measurement of the projected functionality
/// registry.
pub fn Summary() -> String {
	match Catalog() {
		Ok(Registry) => {
			let Measured = Registry.Measure();

			format!(
				"functionality count={} weight={} coverage={}/{} fulfillment={}/{} disabled={}",
				Measured.Count.0,
				Measured.Weight.0,
				Measured.Coverage.Numerator.0,
				Measured.Coverage.Denominator.0,
				Measured.Fulfillment.Numerator.0,
				Measured.Fulfillment.Denominator.0,
				Measured.Disabled.0
			)
		},

		Err(Why) => format!("functionality catalog error: {Why}"),
	}
}

/// Projects the functionality registry to the canonical Ontology TypeRegistry.
pub fn Project_TypeRegistry() -> TypeRegistry {
	match Catalog() {
		Ok(Registry) => Registry.To_TypeRegistry(),

		Err(_) => TypeRegistry::New(),
	}
}

/// Registers one seed, refusing a duplicate functionality identity.
fn Register(
	Registry: &mut FunctionalityRegistry,

	Seed: FunctionalitySeed,
) -> Result<(), String> {
	let Row = Seed.Into_Functionality();

	if Registry.Contains(&Row.Body.ID) {
		return Err(format!(
			"functionality catalog: duplicate id `{}`",
			Row.Body.ID
		));
	}

	Registry.Register(Row);

	Ok(())
}

/// Registers projected rows, refusing any duplicate functionality identity.
fn Register_Rows(
	Registry: &mut FunctionalityRegistry,

	Rows: Vec<Functionality>,
) -> Result<(), String> {
	for Row in Rows {
		if Registry.Contains(&Row.Body.ID) {
			return Err(format!(
				"functionality catalog: duplicate id `{}`",
				Row.Body.ID
			));
		}

		Registry.Register(Row);
	}

	Ok(())
}

/// Maps one package script name to its closed functionality family.
fn Family_Of_Script(Script: &str) -> FunctionalityFamily::Enum {
	let Lower = Script.to_ascii_lowercase();

	if Lower.contains("test") || Lower.contains("vitest") {
		return FunctionalityFamily::Enum::Test;
	}

	if Lower.contains("build")
		|| Lower.contains("compile")
		|| Lower.contains("type-check")
		|| Lower.contains("typecheck")
	{
		return FunctionalityFamily::Enum::Build;
	}

	if Lower.contains("format") || Lower.contains("lint") {
		return FunctionalityFamily::Enum::Tooling;
	}

	FunctionalityFamily::Enum::Tooling
}

/// Maps one generator ledger status label to the canonical lifecycle state.
fn State_Of_Status(Status: &str) -> NoticeStatus::Enum {
	match Status {
		"Active" | "Registered" | "Migrated" | "Implemented" | "Verified" => {
			NoticeStatus::Enum::Implemented
		},

		"Disabled" => NoticeStatus::Enum::Disabled,

		"Stub" => NoticeStatus::Enum::Stub,

		"Missing" => NoticeStatus::Enum::Missing,

		"Legacy" => NoticeStatus::Enum::FallbackOnly,

		_ => NoticeStatus::Enum::Declared,
	}
}

use std::{fs, path::Path};

use ::Common::Notice::{
	ContainerMeasure,
	Functionality,
	FunctionalityFamily,
	FunctionalityGeneration,
	FunctionalityPlane,
	FunctionalityPrimitive,
	FunctionalityRegistry,
	FunctionalitySeed,
	NoticeStatus,
	TypeRegistry,
};
use ::FeatureMatrix::Facts::Read as Read_Fact_Matrix;
use ::GeneratorRegistry::Derivation::Derivations::Fn as Derivations;
use ::GeneratorRegistry::Generator::Generators::Fn as Generators;
use ::VerificationMatrix::Registry::Gaps;
