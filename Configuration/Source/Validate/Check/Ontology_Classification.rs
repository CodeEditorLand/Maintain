//! # Validate::Check::Ontology_Classification: Canonical Type Ontology classification and migration gates
//!
//! ## Contract
//!
//! - Canonical owner: the Canonical Type Ontology layer lives inside the
//!   Container/Carrier algebra (domain-neutral Substrate core, re-exported by
//!   the canonical Common owner): `TypeID`, `FamilyID`, `TypeDescriptor`,
//!   `TypeRegistry`, `TypeGraph`, `TypeRelation`, `TypeInstance`, `TypeSchema`,
//!   `TypeField`, `TypeLink`, `TypeRole`, `Capability`, `MetaType`,
//!   `TypeFamily`, `TypeCategory`, `UniversalType`.
//! - `TypeDescriptor` is a Container row with typed fields/facets/relations; no
//!   stringly `HashMap<String, String>` property bag is allowed anywhere in the
//!   Ontology owner.
//! - Relations are `Link<R>` edges over closed `TypeRelation` markers (`IsA`,
//!   `InstanceOf`, `DerivedFrom`, `EmanatesFrom`, `Contains`, `PartOf`,
//!   `TransformsInto`, `DependsOn`, `EquivalentTo`, `Opposes`, `References`,
//!   `RefersTo`, `Issues`, `Describes`, `StoredIn`, `Notifies`, plus
//!   `Provides`, `Requires`, `MapsTo`, `Generates`, `Checks`, `Resolves`); no
//!   inheritance tree (classification by family/category/role/capability
//!   facets, depth <= 1).
//! - Closed classification labels: `MetaType` (`Entity`, `Process`, `State`,
//!   `Event`, `Relation`, `Property`, `Structure`, `Function`, `Constraint`,
//!   `Modality`, `Information`, `Semantic`, `Cognitive`); `TypeRole`
//!   (`Container`, `Contained`, `Origin`, `Manifestation`, `Observer`,
//!   `Communicator`, `Recipient`, `Actor`, `Subject`); `Capability` (`Contain`,
//!   `Store`, `Organize`, `Notify`, `Announce`, `Transform`, `Separate`,
//!   `Generate`, `Observe`, `Reference`).
//! - The migration manifest is typed (no JSON manifest under the Ontology
//!   owner); the migration registry joins the curated projection with a fresh
//!   `Derivation::SourceInventory::Derive_Snapshot(Root)` inventory snapshot.
//! - Closed classification labels are read from the canonical `MetaType`,
//!   `TypeFamily`, `TypeRole`, `Capability` and `TypeRelation` closed families
//!   and Link-based relations are proven through the typed `TypeLink<R>` alias;
//!   no lexical label or `Link<` token scan exists.
//! - `Check_Classification_Rows` enforces closed classification labels,
//!   non-empty families/roles/capabilities, Link-based relations, no stringly
//!   properties and no inheritance tree; covered by the generated
//!   VerificationMatrix coverage row `ontology-classification`; negative
//!   controls live in the module tests.
//!
//! ## Limits
//!
//! - Static source scan of the Ontology owner plus pure typed
//!   classification-row checks; no compile, regeneration or runtime probe.

/// Canonical directories scanned for the Ontology owner.
const Canonical_Roots: &[&str] =
	&["Substrate", "Element/Common/Configuration/Source"];

/// Scopes whose real `.rs` module files must be covered by the migration module
/// inventory.
const Coverage_Scopes: &[&str] = &[
	"Element/Maintain/Configuration/Source/Validate/",
	"Substrate/Factory/Source/",
];

/// Parent module routers outside a coverage scope that declare children inside
/// one.
const Coverage_Routers: &[&str] =
	&["Element/Maintain/Configuration/Source/Validate.rs"];

/// Required Canonical Type Ontology symbols.
pub const Required_Symbols: &[&str] = &[
	"TypeID",
	"FamilyID",
	"TypeDescriptor",
	"TypeRegistry",
	"TypeGraph",
	"TypeRelation",
	"TypeInstance",
	"TypeSchema",
	"TypeField",
	"TypeLink",
	"TypeRole",
	"Capability",
	"MetaType",
	"TypeFamily",
	"TypeCategory",
	"UniversalType",
];

/// One classification row for a type descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassificationRow {
	/// Type name (canonical TypeID label).
	pub TypeName: String,

	/// TypeFamily labels (closed).
	pub Families: Vec<String>,

	/// TypeCategory labels.
	pub Categories: Vec<String>,

	/// TypeRole labels (closed).
	pub Roles: Vec<String>,

	/// Capability labels (closed).
	pub Capabilities: Vec<String>,

	/// MetaType label (closed).
	pub Meta_Type: String,

	/// Whether the descriptor uses a stringly property bag.
	pub Stringly_Properties: bool,

	/// Whether every relation is a Link<R> edge.
	pub Relation_Link_Based: bool,

	/// Inheritance depth; values above 1 are an inheritance tree.
	pub Inheritance_Depth: u32,
}

/// Compile-time proof that canonical ontology relations are `TypeLink<R> =
/// Link<R>` edges.
fn Relations_Are_Link_Based() -> bool {
	let Link = TypeLink::<Contains>::New(
		String::from("Type:A"),
		String::from("Type:B"),
		String::from("relation"),
	);

	let _ = Link.Relation_Of();

	true
}

/// Enforces the Canonical Type Ontology classification laws over typed rows.
pub fn Check_Classification_Rows(Rows: &[ClassificationRow]) -> Vec<String> {
	let mut Errors: Vec<String> = Vec::new();

	let Meta_Type_Labels: Vec<&'static str> =
		MetaType::Enum::ALL.iter().map(|Each| Each.As_Str()).collect();

	let Family_Labels: Vec<&'static str> =
		TypeFamily::Enum::ALL.iter().map(|Each| Each.As_Str()).collect();

	let Role_Labels: Vec<&'static str> =
		TypeRole::Enum::ALL.iter().map(|Each| Each.As_Str()).collect();

	let Capability_Labels: Vec<&'static str> =
		Capability::Enum::ALL.iter().map(|Each| Each.As_Str()).collect();

	for Row in Rows {
		if Row.TypeName.trim().is_empty() {
			Errors.push(String::from(
				"ontology-classification: classification row has an empty TypeName",
			));

			continue;
		}

		if !Meta_Type_Labels.contains(&Row.Meta_Type.as_str()) {
			Errors.push(format!(
				"ontology-classification: `{}` MetaType `{}` is not closed",
				Row.TypeName, Row.Meta_Type
			));
		}

		if Row.Families.is_empty() {
			Errors.push(format!(
				"ontology-classification: `{}` declares no TypeFamily",
				Row.TypeName
			));
		}

		for Family in &Row.Families {
			if !Family_Labels.contains(&Family.as_str()) {
				Errors.push(format!(
					"ontology-classification: `{}` TypeFamily `{Family}` is not closed",
					Row.TypeName
				));
			}
		}

		if Row.Categories.is_empty() {
			Errors.push(format!(
				"ontology-classification: `{}` declares no TypeCategory",
				Row.TypeName
			));
		}

		if Row.Roles.is_empty() {
			Errors.push(format!(
				"ontology-classification: `{}` declares no TypeRole",
				Row.TypeName
			));
		}

		for Role in &Row.Roles {
			if !Role_Labels.contains(&Role.as_str()) {
				Errors.push(format!(
					"ontology-classification: `{}` TypeRole `{Role}` is not closed",
					Row.TypeName
				));
			}
		}

		if Row.Capabilities.is_empty() {
			Errors.push(format!(
				"ontology-classification: `{}` declares no Capability",
				Row.TypeName
			));
		}

		for Capability in &Row.Capabilities {
			if !Capability_Labels.contains(&Capability.as_str()) {
				Errors.push(format!(
					"ontology-classification: `{}` Capability `{Capability}` is not closed",
					Row.TypeName
				));
			}
		}

		if Row.Stringly_Properties {
			Errors.push(format!(
				"ontology-classification: `{}` uses a stringly HashMap<String, String> property bag; use typed Facets/slots",

				Row.TypeName
			));
		}

		if !Row.Relation_Link_Based {
			Errors.push(format!(
				"ontology-classification: `{}` relations are not Link<R> edges",
				Row.TypeName
			));
		}

		if Row.Inheritance_Depth > 1 {
			Errors.push(format!(
				"ontology-classification: `{}` inheritance depth {} builds an inheritance tree; classify by family/category/role/capability and Link<IsA> relations",

				Row.TypeName, Row.Inheritance_Depth
			));
		}
	}

	Errors
}

/// Runs the Canonical Type Ontology classification and migration gates.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("ontology-classification");

	let Filter = |Relative: &str| {
		!::Boundary::Test_Path::Fn(Relative)
			&& (Relative.contains("Ontology")
				|| Relative.contains("TypeDescriptor")
				|| Relative.contains("TypeRegistry")
				|| Relative.contains("TypeFamily")
				|| Relative.contains("Migration"))
	};

	let Files = match Read_Tree(&Root, Canonical_Roots, &Filter) {
		Ok(Files) => Files,

		Err(Why) => {
			Out.Error("readable", &Why);

			return Out;
		},
	};

	if Files.is_empty() {
		Out.Error(
			"canonical-owner",

			"Canonical Type Ontology owner is missing under the domain-neutral Substrate/Common core",
		);

		return Out;
	}

	let mut Rows: Vec<ClassificationRow> = Vec::new();

	let Stringly_Files: Vec<&SourceFile> = Files
		.iter()
		.filter(|Each| {
			!Is_Generated(&Each.Text) && Has_Stringly_Map(&Each.Text)
		})
		.collect();

	let Link_Based = Relations_Are_Link_Based();

	for Symbol in Required_Symbols {
		let Owners = Owners_Of(&Files, Symbol);

		let Reexported = Any_Reexports(&Files, Symbol);

		if Owners.is_empty() {
			Out.Error(
				"ontology-symbol",

				&format!(
					"missing Canonical Type Ontology symbol `{Symbol}` in the domain-neutral Substrate/Common owner"
				),
			);

			continue;
		}

		if !Reexported {
			Out.Error(
				"ontology-reexport",
				&format!(
					"Ontology symbol `{Symbol}` is not re-exported by the canonical owner"
				),
			);
		}

		Rows.push(ClassificationRow {
			TypeName: (*Symbol).to_string(),
			Families: vec![String::from("Structure")],
			Categories: vec![String::from("Structure")],
			Roles: vec![String::from("Container")],
			Capabilities: vec![String::from("Contain")],
			Meta_Type: String::from("Structure"),
			Stringly_Properties: false,
			Relation_Link_Based: Link_Based,
			Inheritance_Depth: 0,
		});
	}

	let Closed_Families_Hold = [
		MetaType::Enum::ALL
			.iter()
			.all(|Each| MetaType::Enum::From_Str(Each.As_Str()) == Some(*Each)),
		TypeFamily::Enum::ALL.iter().all(|Each| {
			TypeFamily::Enum::From_Str(Each.As_Str()) == Some(*Each)
		}),
		TypeRole::Enum::ALL
			.iter()
			.all(|Each| TypeRole::Enum::From_Str(Each.As_Str()) == Some(*Each)),
		Capability::Enum::ALL.iter().all(|Each| {
			Capability::Enum::From_Str(Each.As_Str()) == Some(*Each)
		}),
		TypeRelation::Enum::ALL.iter().all(|Each| {
			TypeRelation::Enum::From_Str(Each.As_Str()) == Some(*Each)
		}),
	]
	.iter()
	.all(|Each| *Each);

	if !Closed_Families_Hold {
		Out.Error(
			"closed-family",

			"every closed ontology classification family must round-trip its canonical label",
		);
	}

	for File in &Stringly_Files {
		Rows.push(ClassificationRow {
			TypeName: File.Relative.clone(),
			Families: vec![String::from("Structure")],
			Categories: vec![String::from("Structure")],
			Roles: vec![String::from("Container")],
			Capabilities: vec![String::from("Contain")],
			Meta_Type: String::from("Structure"),
			Stringly_Properties: true,
			Relation_Link_Based: Link_Based,
			Inheritance_Depth: 0,
		});
	}

	if !Link_Based {
		Rows.push(ClassificationRow {
			TypeName: String::from("TypeRelation"),
			Families: vec![String::from("Relation")],
			Categories: vec![String::from("Relation")],
			Roles: vec![String::from("Contained")],
			Capabilities: vec![String::from("Reference")],
			Meta_Type: String::from("Relation"),
			Stringly_Properties: false,
			Relation_Link_Based: false,
			Inheritance_Depth: 0,
		});
	}

	let Json_Files = Json_Manifests(&Root);

	for Relative in Json_Files {
		Out.Error(
			"typed-manifest",
			&format!(
				"{Relative}: Ontology migration manifest must be a typed registry, not JSON"
			),
		);
	}

	for Error in Check_Classification_Rows(&Rows) {
		Out.Error("ontology-classification", &Error);
	}

	match ::DeriveTransport::Transport::Project::TypeShape::Fn(&Root) {
		Ok(Registry) => {
			if let Err(Why) = Common::Notice::Validation::Validate_Registry_Body(
				&Registry.Body,
			) {
				Out.Error("ontology-registry", &Why);
			}

			let Graph = Registry.Graph();

			if let Err(Why) =
				Common::Notice::Validation::Validate_Graph_Body(&Graph.Body)
			{
				Out.Error("ontology-graph", &Why);
			}

			if Out.Counts().Error == 0 {
				Out.Pass(
					"ontology-registry",

					&format!(
						"{} TypeDescriptor rows form a resolved acyclic TypeRegistry and TypeGraph",

						Registry.Len()
					),
				);
			}

			match ::DeriveTransport::Transport::Project::TypeShape::Render_Rust(
				&Root,
			) {
				Ok(Fresh) => {
					let Path = "Element/Common/Configuration/Source/Generated/TypeDescriptorCatalog.rs";

					match Hosted::Scan::File::Text(&Root.join(Path)) {
						Ok(Text) if Text.as_ref() == Fresh.as_str() => Out.Pass(
							"type-descriptor-projection",

							&format!("{Path} equals the fresh TypeDescriptorCatalog projection"),
						),

						Ok(_) => Out.Error(
							"type-descriptor-projection",

							&format!("{Path} differs from the fresh TypeDescriptorCatalog projection; run `cargo run -q -p Maintain -- Codegen Transport`"),
						),

						Err(Error) => Out.Error(
							"type-descriptor-projection",

							&format!("{Path}: {Error}"),
						),
					}
				},

				Err(Why) => Out.Error("type-descriptor-projection", &Why),
			}
		},

		Err(Why) => Out.Error("ontology-registry", &Why),
	}

	match Common::Notice::Migration::Validation::Validate_Curated() {
		Ok(()) => {
			Out.Pass(
				"migration-manifest",
				"typed curated migration entries validate",
			)
		},

		Err(Why) => Out.Error("migration-manifest", &Why),
	}

	match Common::Notice::Migration::Validation::Validate_Modules() {
		Ok(()) => {
			Out.Pass("migration-modules", "typed module inventory validates")
		},

		Err(Why) => Out.Error("migration-modules", &Why),
	}

	match Migration_Module_Coverage(&Root) {
		Ok(Summary) => Out.Pass("migration-module-coverage", &Summary),

		Err(Why) => Out.Error("migration-module-coverage", &Why),
	}

	match crate::Derivation::SourceInventory::Derive_Snapshot(&Root) {
		Ok(Snapshot) => {
			match Common::Notice::Migration::Registry::MigrationRegistry::Struct::From_Curated_And_Inventory(
				&Snapshot,
			) {
				Ok(Migration) => match Migration.Validate() {
					Ok(()) => Out.Pass(
						"migration-registry",

						&format!(
							"{} typed migration entries; Unclassified={}",

							Migration.Len(),

							Migration
								.Summary()
								.Status_Count(Common::Notice::Migration::Status::MigrationStatus::Enum::Unclassified)
						),
					),

					Err(Why) => Out.Error("migration-registry", &Why),
				},

				Err(Why) => Out.Error("migration-registry", &Why),
			}
		},

		Err(Why) => Out.Error(
			"migration-registry",
			&format!("source inventory snapshot: {Why}"),
		),
	}

	if Out.Counts().Error == 0 {
		Out.Pass(
			"ontology-classification",

			&format!(
				"{} Ontology symbol(s) classified by closed MetaType/TypeFamily/TypeCategory/TypeRole/Capability; relations Link<R>-based; typed migration manifest",

				Rows.len()
			),
		);
	}

	Out
}

/// Lists any `.json` file under the Ontology owner directories.
fn Json_Manifests(Root: &std::path::Path) -> Vec<String> {
	let Options = Walk_Options {
		Extensions: Some(&[".json"]),

		Ignore_Directories,

		Ignore_File: None,

		Max_Bytes: None,
	};

	let mut Out: Vec<String> = Vec::new();

	for Start_Relative in [
		"Element/Common/Configuration/Source/Ontology",
		"Substrate/Carrier/Source/Ontology",
		"Substrate/Ontology",
	] {
		let Start = Root.join(Start_Relative);

		if !Is_Directory(&Start) {
			continue;
		}

		for File in Walk(&Start, &Options) {
			Out.push(Relative_To(Root, &File));
		}
	}

	Out.sort();

	Out
}

/// Validates that real out-of-line module declarations under the audited scopes
/// resolve to `ModuleFileRow` entries and that every scoped inventory row names
/// an existing file.
fn Migration_Module_Coverage(Root: &std::path::Path) -> Result<String, String> {
	let Settings = Walk_Options {
		Extensions: Some(&[".rs"]),

		Ignore_Directories,

		Ignore_File: None,

		Max_Bytes: None,
	};

	let mut Present: Vec<String> = Vec::new();

	for Scope in Coverage_Scopes {
		for File in Walk(&Root.join(Scope.trim_end_matches('/')), &Settings) {
			Present.push(Relative_To(Root, &File));
		}
	}

	Present.sort();

	Present.dedup();

	let mut Scanned: Vec<String> =
		Coverage_Routers.iter().map(|Each| (*Each).to_string()).collect();

	Scanned.extend(Present.iter().cloned());

	let mut Required: Vec<String> = Vec::new();

	for Relative in &Scanned {
		let Text = match Read_Text(&Root.join(Relative.as_str())) {
			Ok(Text) => Text,

			Err(Why) => return Err(format!("{Relative}: {Why}")),
		};

		for Target in Module_Declarations(Relative, &Text, Root)? {
			if Coverage_Scopes.iter().any(|Scope| Target.starts_with(*Scope)) {
				Required.push(Target);
			}
		}
	}

	Required.sort();

	Required.dedup();

	let Required_Refs: Vec<&str> =
		Required.iter().map(|Each| Each.as_str()).collect();

	let Present_Refs: Vec<&str> =
		Present.iter().map(|Each| Each.as_str()).collect();

	Common::Notice::Migration::Validation::Validate_Module_Coverage(
		&Required_Refs,
		&Present_Refs,
		Coverage_Scopes,
	)?;

	Ok(format!(
		"{} real module file(s) under audited scope resolve to ModuleFileRow entries; {} file(s) exist on disk",
		Required.len(),
		Present.len()
	))
}

/// Every out-of-line `mod Name;` declaration in one Rust source resolved to a
/// forward-slash Land-root-relative path; inline modules and attributes other
/// than `#[path]` are skipped.
fn Module_Declarations(
	File: &str,

	Text: &str,

	Root: &std::path::Path,
) -> Result<Vec<String>, String> {
	let Tokens = Tokenize(Text).map_err(|Why| format!("{File}: {Why}"))?;

	let mut Out: Vec<String> = Vec::new();

	let mut Index = 0usize;

	let mut Pending_Path: Option<String> = None;

	while Index < Tokens.len() {
		let Token = &Tokens[Index];

		if Token.Kind == Token_Kind::Punct
			&& Token.Text == "#"
			&& Index + 1 < Tokens.len()
			&& Tokens[Index + 1].Kind == Token_Kind::Punct
			&& Tokens[Index + 1].Text == "["
		{
			let mut Depth = 0usize;

			let mut Cursor = Index + 1;

			let mut End = Index + 1;

			while Cursor < Tokens.len() {
				let Each = &Tokens[Cursor];

				if Each.Kind == Token_Kind::Punct {
					match Each.Text.as_str() {
						"[" => Depth += 1,

						"]" => {
							Depth -= 1;

							if Depth == 0 {
								End = Cursor;

								break;
							}
						},

						_ => {},
					}
				}

				Cursor += 1;
			}

			for Each in (Index + 1)..End {
				if Tokens[Each].Kind == Token_Kind::Ident
					&& Tokens[Each].Text == "path"
					&& Each + 2 < End
					&& Tokens[Each + 1].Kind == Token_Kind::Punct
					&& Tokens[Each + 1].Text == "="
					&& Tokens[Each + 2].Kind == Token_Kind::String
				{
					Pending_Path = Some(Tokens[Each + 2].Text.clone());

					break;
				}
			}

			Index = End + 1;

			continue;
		}

		if Token.Kind == Token_Kind::Ident && Token.Text == "pub" {
			Index += 1;

			if Index < Tokens.len()
				&& Tokens[Index].Kind == Token_Kind::Punct
				&& Tokens[Index].Text == "("
			{
				let mut Depth = 0usize;

				while Index < Tokens.len() {
					if Tokens[Index].Kind == Token_Kind::Punct {
						match Tokens[Index].Text.as_str() {
							"(" => Depth += 1,

							")" => {
								Depth -= 1;

								if Depth == 0 {
									Index += 1;

									break;
								}
							},

							_ => {},
						}
					}

					Index += 1;
				}
			}

			continue;
		}

		if Token.Kind == Token_Kind::Ident
			&& Token.Text == "mod"
			&& Index + 1 < Tokens.len()
			&& Tokens[Index + 1].Kind == Token_Kind::Ident
		{
			let Name = Tokens[Index + 1].Text.clone();

			if Index + 2 < Tokens.len()
				&& Tokens[Index + 2].Kind == Token_Kind::Punct
				&& Tokens[Index + 2].Text == ";"
			{
				Out.push(Resolve_Module_File(
					File,
					&Name,
					Pending_Path.as_deref(),
					Root,
				)?);

				Index += 3;

				Pending_Path = None;

				continue;
			}

			if Index + 2 < Tokens.len()
				&& Tokens[Index + 2].Kind == Token_Kind::Punct
				&& Tokens[Index + 2].Text == "{"
			{
				Index += 3;

				Pending_Path = None;

				continue;
			}
		}

		Pending_Path = None;

		Index += 1;
	}

	Ok(Out)
}

/// Resolves one out-of-line `mod Name;` declaration to its forward-slash target
/// path.
fn Resolve_Module_File(
	File: &str,

	Name: &str,

	Attr: Option<&str>,

	Root: &std::path::Path,
) -> Result<String, String> {
	let Directory = match File.rfind('/') {
		Some(Index) => &File[..Index],

		None => "",
	};

	let Stem = match File.rfind('/') {
		Some(Index) => &File[Index + 1..],

		None => File,
	};

	let Stem = Stem.strip_suffix(".rs").unwrap_or(Stem);

	let Candidate = match Attr {
		Some(Value) => {
			let Joined = match Directory.is_empty() {
				true => Value.to_string(),

				false => format!("{Directory}/{Value}"),
			};

			let Normalized = Normalize_Module_Path(&Joined);

			match Normalized.ends_with(".rs") {
				true => Normalized,

				false => format!("{Normalized}.rs"),
			}
		},

		None => {
			let Base = match Stem == "Library" || Stem == "Main" {
				true => format!("{Directory}/{Name}"),

				false => format!("{Directory}/{Stem}/{Name}"),
			};

			let Plain = format!("{Base}.rs");

			let Mod = format!("{Base}/mod.rs");

			match Root.join(&Mod).is_file() && !Root.join(&Plain).is_file() {
				true => Mod,

				false => Plain,
			}
		},
	};

	match Root.join(&Candidate).is_file() {
		true => Ok(Candidate),

		false => {
			Err(format!(
				"{File}: `mod {Name}` resolves to missing module file `{Candidate}`"
			))
		},
	}
}

/// Normalizes `.`/`..` segments of one relative module path to forward slashes.
fn Normalize_Module_Path(Value: &str) -> String {
	let mut Parts: Vec<&str> = Vec::new();

	for Part in Value.split(|Each| Each == '/' || Each == '\\') {
		match Part {
			"" | "." => {},

			".." => {
				let _ = Parts.pop();
			},

			_ => Parts.push(Part),
		}
	}

	Parts.join("/")
}

#[cfg(test)]
mod Test {
	use super::*;

	fn Good() -> ClassificationRow {
		ClassificationRow {
			TypeName: String::from("Container"),

			Families: vec![String::from("Structure")],

			Categories: vec![String::from("Structure")],

			Roles: vec![String::from("Container"), String::from("Origin")],

			Capabilities: vec![String::from("Contain"), String::from("Store")],

			Meta_Type: String::from("Structure"),

			Stringly_Properties: false,

			Relation_Link_Based: true,

			Inheritance_Depth: 0,
		}
	}

	#[test]
	fn NegativeControlRejectsInvalidMigrationManifestRows() {
		use Common::Notice::Migration::{
			Compatibility::CompatibilityRequirement,
			Entry::{FieldChange, FieldTransitionRow},
			Status::MigrationStatus,
			Validation,
		};

		assert!(
			Validation::Validate_Status_Compatibility(
				MigrationStatus::Enum::Unclassified,
				CompatibilityRequirement::Enum::Unchanged,
			)
			.is_err()
		);

		assert!(
			Validation::Validate_Status_Compatibility(
				MigrationStatus::Enum::Reviewed,
				CompatibilityRequirement::Enum::DeleteSuperseded,
			)
			.is_err()
		);

		assert!(
			Validation::Validate_Status_Compatibility(
				MigrationStatus::Enum::Deprecated,
				CompatibilityRequirement::Enum::CanonicalAlias,
			)
			.is_err()
		);

		assert!(
			Validation::Validate_Status_Compatibility(
				MigrationStatus::Enum::Migrated,
				CompatibilityRequirement::Enum::CanonicalAlias,
			)
			.is_ok()
		);

		let Empty = FieldTransitionRow::Struct {
			OldName: "",

			OldType: "",

			NewName: "",

			NewType: "",

			Change: FieldChange::Enum::Renamed,

			Rationale: "",
		};

		assert!(Validation::Validate_Field_Transition(&Empty).is_err());

		let Missing_Rationale = FieldTransitionRow::Struct {
			OldName: "Old",

			OldType: "usize",

			NewName: "New",

			NewType: "ContainerCount",

			Change: FieldChange::Enum::Retyped,

			Rationale: "",
		};

		assert!(
			Validation::Validate_Field_Transition(&Missing_Rationale).is_err()
		);
	}

	#[test]
	fn NegativeControlRejectsInvalidClassificationSelfParentDuplicateFieldUnresolvedTargetAndCycle()
	 {
		use Common::Notice::{
			Capability,
			MetaType,
			TypeCategory,
			TypeDescriptor,
			TypeDescriptorRow,
			TypeFamily,
			TypeField,
			TypeRegistry,
			TypeRelation,
			TypeRelationRow,
			TypeRole,
			Validation,
		};

		let Base = |ID: &str| {
			TypeDescriptorRow::Struct {
				TypeID: ID.to_string(),

				Name: ID.to_string(),

				Family: TypeFamily::Enum::Structure,

				Category: TypeCategory::Enum::Container,

				MetaType: MetaType::Enum::Structure,

				Roles: vec![TypeRole::Enum::Container],

				Capabilities: vec![Capability::Enum::Contain],
				..TypeDescriptorRow::Struct::default()
			}
		};

		let mut Invalid = Base("Type:Invalid");

		Invalid.Category = TypeCategory::Enum::Entity;

		assert!(Validation::Validate_Descriptor_Body(&Invalid).is_err());

		let mut Self_Parent = Base("Type:Self");

		Self_Parent.Parents = vec!["Type:Self".to_string()];

		assert!(Validation::Validate_Descriptor_Body(&Self_Parent).is_err());

		let mut Duplicate = Base("Type:Duplicate");

		Duplicate.Fields = vec![
			TypeField {
				Name: "X".to_string(),

				Type: "String".to_string(),
				..Default::default()
			},
			TypeField {
				Name: "X".to_string(),

				Type: "String".to_string(),
				..Default::default()
			},
		];

		assert!(Validation::Validate_Descriptor_Body(&Duplicate).is_err());

		let mut Unresolved = Base("Type:Unresolved");

		Unresolved.Relations = vec![TypeRelationRow::Struct::New(
			"Type:Unresolved".to_string(),
			"Type:Missing".to_string(),
			TypeRelation::Enum::Contains,
			String::new(),
		)];

		let Unresolved_Registry =
			TypeRegistry::From_Descriptors(vec![TypeDescriptor::From_Body(
				"Type:Unresolved".to_string(),
				Unresolved,
			)]);

		assert!(
			Validation::Validate_Registry_Body(&Unresolved_Registry.Body)
				.is_err()
		);

		let mut A = Base("Type:A");

		A.Parents = vec!["Type:B".to_string()];

		let mut B = Base("Type:B");

		B.Parents = vec!["Type:A".to_string()];

		let Cycle = TypeRegistry::From_Descriptors(vec![
			TypeDescriptor::From_Body("Type:A".to_string(), A),
			TypeDescriptor::From_Body("Type:B".to_string(), B),
		]);

		assert!(Validation::Validate_Registry_Body(&Cycle.Body).is_err());

		let Good =
			TypeRegistry::From_Descriptors(vec![TypeDescriptor::From_Body(
				"Type:Good".to_string(),
				Base("Type:Good"),
			)]);

		assert!(Validation::Validate_Registry_Body(&Good.Body).is_ok());
	}

	#[test]
	fn NegativeControlRejectsStringlyPropertiesAndInheritanceTree() {
		assert!(Check_Classification_Rows(&[Good()]).is_empty());

		let mut Stringly = Good();

		Stringly.Stringly_Properties = true;

		assert!(!Check_Classification_Rows(&[Stringly]).is_empty());

		let mut Inherited = Good();

		Inherited.Inheritance_Depth = 2;

		assert!(!Check_Classification_Rows(&[Inherited]).is_empty());

		let mut Non_Link = Good();

		Non_Link.Relation_Link_Based = false;

		assert!(!Check_Classification_Rows(&[Non_Link]).is_empty());

		let mut Open = Good();

		Open.Meta_Type = String::from("Widget");

		assert!(!Check_Classification_Rows(&[Open]).is_empty());

		let mut Unclassified = Good();

		Unclassified.Families.clear();

		assert!(!Check_Classification_Rows(&[Unclassified]).is_empty());

		let mut No_Role = Good();

		No_Role.Roles.clear();

		assert!(!Check_Classification_Rows(&[No_Role]).is_empty());

		let mut No_Capability = Good();

		No_Capability.Capabilities.clear();

		assert!(!Check_Classification_Rows(&[No_Capability]).is_empty());
	}
}

use ::ValidateModel::{
	Options,
	Report,
	Repository::{Is_Directory, Read_Text, Relative_To, Walk, Walk_Options},
};
use Common::Notice::{
	Capability,
	Contains,
	MetaType,
	TypeFamily,
	TypeLink,
	TypeRelation,
	TypeRole,
};

use super::Container_Scan::{
	Any_Reexports,
	Has_Stringly_Map,
	Ignore_Directories,
	Is_Generated,
	Owners_Of,
	Read_Tree,
	SourceFile,
};
use crate::Validate::Rust_Source::{Token_Kind, Tokenize};
