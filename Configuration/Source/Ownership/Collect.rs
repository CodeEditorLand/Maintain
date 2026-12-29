//! # Ownership::Collect: derive the artifact ownership map from declarations and facts
//!
//! ## Contract
//!
//! - `Build(Root) -> Map`: reads the typed generation-ledger view
//!   (`Registry::Ledger::Fn()`) for producer rows, expands every declared file,
//!   directory and runtime redb output, scans the generated roots on disk for
//!   undeclared artifacts, classifies storage and format through
//!   `Provenance::Contract` and `Validate::Check::JSON_Boundary`, computes
//!   declared consumers from the host Element, producer owner and producer
//!   `Inputs`, and runs `Check::Audit` for the gate findings.
//! - `MUST` derive every row from declarations and filesystem facts; no
//!   hand-maintained artifact table lives in this module.
//! - `MUST` scan `.config/land/generated/**` and every `Generated` directory
//!   under a workspace `Element/**` tree (root Cargo workspace excludes are
//!   skipped) except `Documentation`, `Target`, `node_modules`,
//!   `.git` and `Test` harness trees, authored Rust module directories named
//!   `Generated` (a sibling `Generated.rs` module index whose files carry no
//!   `Hosted::Provenance` banner) and vendored `.d.ts`-only declaration trees.
//! - `MUST` sort producers by id and artifacts by path for deterministic
//!   rendering.
//!
//! ## Limits
//!
//! - Generated files under `Element/*/Test/**` are test harness output, not
//!   product artifacts, and are excluded from the disk scan.
//! - Transient generation state (a `.staging-*` write directory or the
//!   `.fact.lock` generation lock owned by the fact scan) is not a generated
//!   artifact and is excluded from the disk scan.
//! - Format classification is path/extension based; content semantics stay with
//!   the owning generator's certificate and gate.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

/// Derive the ownership map for one Land root.
pub fn Build(Root:&Path) -> Result<super::Model::Map, String> {
	Build_From(Root, &crate::Registry::Ledger::Fn())
}

/// Derive the ownership map for one Land root from an explicit ledger view.
pub fn Build_From(
	Root:&Path,

	Ledger:&crate::Registry::Ledger::Struct,
) -> Result<super::Model::Map, String> {
	let mut Producers = Collect_Producers(Ledger);

	// The ownership generator declares its own projection here until
	// the unified registry ledger carries the same `Maintain.Ownership` row;
	// once the ledger row exists it is used instead and no duplicate appears.
	if !Producers.iter().any(|Each| Each.ID == super::Contract::Domain_ID) {
		Producers.push(super::Model::Producer {
			ID:super::Contract::Domain_ID.to_string(),
			Kind:String::from("Artifact"),
			Owner:String::from("Maintain"),
			Crate:super::Contract::Owner_Crate("Maintain"),
			Producer:super::Contract::Generator.to_string(),
			Source:String::from(
				"Element/Maintain/Configuration/Source/Ownership.rs",
			),
			Version:super::Contract::Domain_Version.to_string(),
			Schema:super::Contract::Schema.to_string(),
			Certificate:String::new(),
			Gate:String::from("ownership"),
			Regen:super::Contract::Regen_Command.to_string(),
			Policy:String::from("CheckedIn"),
			Inputs:vec![
				String::from(
					"Element/Maintain/Configuration/Source/Registry.rs",
					"Element/Maintain/Generator/Source/Registry.rs",
				),
				String::from("Element/Maintain/Configuration/Source/Registry"),
				String::from(
					"Element/Maintain/Configuration/Source/Validate/Check/JSON_Boundary.rs",
				),
			],
			Outputs:vec![super::Contract::Map_Artifact_Relative.to_string()],
		});

		Producers.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));
	}

	let mut Artifacts:BTreeMap<String, super::Model::Artifact> =
		BTreeMap::new();

	for Producer in &Producers {
		Collect_Declared(Root, Producer, &mut Artifacts);
	}

	Collect_Runtime(Root, &mut Artifacts);

	let mut Disk:Vec<String> = Vec::new();

	Walk_Generated(&Root.join(".config/land/generated"), Root, &mut Disk, true);

	let Excluded =
		crate::Build::Resolution::WorkspaceTopology::Member::Exclude_List(Root);

	Walk_Element_Generated(&Root.join("Element"), Root, &Excluded, &mut Disk);

	for Relative in Disk {
		if Artifacts.contains_key(&Relative) {
			continue;
		}

		let Host = super::Contract::Host(&Relative);

		let Storage = super::Contract::Storage(&Relative).to_string();

		Artifacts.insert(
			Relative.clone(),
			super::Model::Artifact {
				Path:Relative.clone(),
				Kind:String::from("Unowned"),
				Owner:String::new(),
				Crate:String::new(),
				Host,
				Producer:String::new(),
				Consumers:Vec::new(),
				Storage,
				Format:String::new(),
				Freshness:String::from("none"),
				Certificate:String::new(),
				Gate:String::new(),
				Declared:false,
				Exists:true,
			},
		);
	}

	for Row in Artifacts.values_mut() {
		Row.Format = Classify_Format(&Row.Path, &Row.Kind).to_string();
	}

	for Row in Artifacts.values_mut() {
		let mut Consumers:BTreeSet<String> = BTreeSet::new();

		if !Row.Host.is_empty() {
			Consumers.insert(Row.Host.clone());
		}

		if Row.Kind == "RuntimeStore" {
			Consumers.insert(String::from("Store"));
		}

		for Producer in &Producers {
			if Producer.ID == Row.Producer {
				Consumers.insert(Producer.Owner.clone());

				Consumers.insert(Producer.ID.clone());
			}

			if Producer
				.Inputs
				.iter()
				.any(|Input| Input_Matches(Input, &Row.Path))
			{
				Consumers.insert(Producer.ID.clone());

				Consumers.insert(Producer.Owner.clone());
			}
		}

		Consumers.retain(|Each| !Each.is_empty());

		Row.Consumers = Consumers.into_iter().collect();
	}

	let mut Map = super::Model::Map {
		Schema:super::Contract::Schema.to_string(),

		Generator:super::Contract::Generator.to_string(),

		Producers,

		Artifacts:Artifacts.into_values().collect(),

		Findings:Vec::new(),
	};

	super::Check::Audit(Root, &mut Map);

	Ok(Map)
}

/// Convert the ledger's generator and artifact rows into producer rows.
fn Collect_Producers(
	Ledger:&crate::Registry::Ledger::Struct,
) -> Vec<super::Model::Producer> {
	let mut Producers:Vec<super::Model::Producer> = Vec::new();

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		Producers.push(super::Model::Producer {
			ID:Row.ID.clone(),
			Kind:String::from("Generator"),
			Owner:Row.Owner.clone(),
			Crate:super::Contract::Owner_Crate(&Row.Owner),
			Producer:Row.Producer.clone(),
			Source:Row.Source.clone(),
			Version:Row.Version.clone(),
			Schema:Row.Schema.clone(),
			Certificate:Row.Certificate.clone(),
			Gate:Row.Gate.clone(),
			Regen:Row.Regen.clone(),
			Policy:Row.Policy.clone(),
			Inputs:Row.Inputs.clone(),
			Outputs:Row.Outputs.clone(),
		});
	}

	for Row in &Ledger.Artifacts {
		Producers.push(super::Model::Producer {
			ID:Row.ID.clone(),
			Kind:String::from("Artifact"),
			Owner:Row.Domain.clone(),
			Crate:super::Contract::Owner_Crate(&Row.Domain),
			Producer:Row.Producer.clone(),
			Source:Row.Source.clone(),
			Version:Row.Version.clone(),
			Schema:Row.Schema.clone(),
			Certificate:Row.Certificate.clone(),
			Gate:Row.Gate.clone(),
			Regen:Row.Regen.clone(),
			Policy:Row.Policy.clone(),
			Inputs:Row.Inputs.clone(),
			Outputs:Row.Outputs.clone(),
		});
	}

	Producers.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	Producers
}

/// Expand one producer's declared outputs into artifact rows.
fn Collect_Declared(
	Root:&Path,

	Producer:&super::Model::Producer,

	Artifacts:&mut BTreeMap<String, super::Model::Artifact>,
) {
	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Raw in &Producer.Outputs {
		let Trimmed = Raw.trim();

		let Relative = if Trimmed.starts_with("Target/Knowledge.redb#") {
			Trimmed.to_string()
		} else {
			Raw.split('#').next().unwrap_or(Raw.as_str()).trim().to_string()
		};

		if Relative.is_empty() || !Seen.insert(Relative.clone()) {
			continue;
		}

		if Relative.starts_with("Target/Knowledge.redb#") {
			Insert_Declared(
				Artifacts,
				&Relative,
				Producer,
				"RuntimeStore",
				Root.join(Common::Profile::Layout::Build::StoreFile::Const)
					.is_file(),
			);

			if let Some(Row) = Artifacts.get_mut(&Relative) {
				Row.Format = String::from("Binary");

				Row.Freshness = String::from("redb");

				Row.Gate = String::from("derived-store");
			}

			continue;
		}

		let Absolute = Root.join(&Relative);

		let Metadata = std::fs::metadata(&Absolute).ok();

		if Metadata.as_ref().map(|Each| Each.is_dir()).unwrap_or(false) {
			let mut Files:Vec<PathBuf> = Vec::new();

			Walk_Files(&Absolute, &mut Files);

			if Files.is_empty() {
				Insert_Declared(
					Artifacts,
					&Relative,
					Producer,
					"Directory",
					true,
				);

				continue;
			}

			for File in Files {
				Insert_Declared(
					Artifacts,
					&Relative_Path(Root, &File),
					Producer,
					"File",
					true,
				);
			}

			continue;
		}

		if Metadata.as_ref().map(|Each| Each.is_file()).unwrap_or(false) {
			Insert_Declared(Artifacts, &Relative, Producer, "File", true);

			continue;
		}

		if super::Contract::Storage(&Relative)
			== super::Contract::Storage_CheckedIn
		{
			Insert_Declared(Artifacts, &Relative, Producer, "Missing", false);
		} else {
			Insert_Declared(
				Artifacts,
				&Relative,
				Producer,
				"BuildOutput",
				false,
			);
		}
	}
}

/// Insert one declared artifact row, keeping the first producer on a collision.
fn Insert_Declared(
	Artifacts:&mut BTreeMap<String, super::Model::Artifact>,

	Relative:&str,

	Producer:&super::Model::Producer,

	Kind:&str,

	Exists:bool,
) {
	if Artifacts.contains_key(Relative) {
		return;
	}

	let Freshness = if !Producer.Certificate.is_empty() {
		format!("certificate:{}", Producer.Certificate)
	} else if !Producer.Gate.is_empty() {
		format!("gate:{}", Producer.Gate)
	} else {
		String::from("provenance-digest")
	};

	let Certificate = if Relative == Producer.Certificate
		|| super::Contract::Is_Certificate(Relative)
	{
		Producer.Certificate.clone()
	} else {
		String::new()
	};

	let Storage = super::Contract::Storage(Relative).to_string();

	Artifacts.insert(
		Relative.to_string(),
		super::Model::Artifact {
			Path:Relative.to_string(),
			Kind:Kind.to_string(),
			Owner:Producer.Owner.clone(),
			Crate:Producer.Crate.clone(),
			Host:super::Contract::Host(Relative),
			Producer:Producer.ID.clone(),
			Consumers:Vec::new(),
			Storage,
			Format:String::new(),
			Freshness,
			Certificate,
			Gate:Producer.Gate.clone(),
			Declared:true,
			Exists,
		},
	);
}

/// Add one runtime redb row per `Store::Derived::Kind`.
fn Collect_Runtime(
	Root:&Path,

	Artifacts:&mut BTreeMap<String, super::Model::Artifact>,
) {
	let Store_Exists =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const).is_file();

	for Kind in Store::Derived::Kind::All() {
		let Name = Kind.Name();

		let Producer = Store::Derived::Schema::For::Fn(Kind).Producer;

		let Owner = Producer.split('.').next().unwrap_or("Store").to_string();

		let Path = format!("Target/Knowledge.redb#Derived{Name}");

		Artifacts.entry(Path.clone()).or_insert_with(|| {
			super::Model::Artifact {
				Path,
				Kind:String::from("RuntimeStore"),
				Crate:super::Contract::Owner_Crate(&Owner),
				Owner,
				Host:String::from("Runtime"),
				Producer:Producer.to_string(),
				Consumers:Vec::new(),
				Storage:super::Contract::Storage_RuntimeRedb.to_string(),
				Format:String::from("Binary"),
				Freshness:String::from("redb"),
				Certificate:String::new(),
				Gate:String::from("derived-store"),
				Declared:true,
				Exists:Store_Exists,
			}
		});
	}
}

/// Classify an artifact's format from its path and kind.
pub fn Classify_Format(Path:&str, Kind:&str) -> &'static str {
	if Kind == "RuntimeStore" {
		return "Binary";
	}

	if Kind == "Directory" {
		return "Directory";
	}

	let Lower = Path.to_ascii_lowercase();

	if Lower.ends_with(".json") {
		if super::Contract::Is_Certificate(Path) {
			return "CertificateJSON";
		}

		let Name = Path.rsplit('/').next().unwrap_or(Path);

		// Build outputs and external product/Tauri manifests are JSON wire
		// boundaries, not checked-in internal derivation artifacts.
		if super::Contract::Storage(Path) != super::Contract::Storage_CheckedIn
			|| Name == "product.json"
			|| Name == "tauri.conf.json"
			|| Name.starts_with("tauri.conf.")
			|| Path.starts_with("Element/Mountain/capabilities/")
		{
			return "JSONAllowed";
		}

		for Rule in crate::Validate::Check::JSON_Boundary::Rules {
			if crate::Validate::Check::JSON_Boundary::Pattern_Matches(
				Rule.Pattern,
				Path,
			) {
				return match Rule.Class {
					crate::Validate::Check::JSON_Boundary::Class::External
					| crate::Validate::Check::JSON_Boundary::Class::Fixture => "JSONAllowed",

					crate::Validate::Check::JSON_Boundary::Class::Legacy => {
						"LegacyJSON"
					},
				};
			}
		}

		return "InternalJSON";
	}

	if Lower.ends_with(".rs") {
		return "TypedRust";
	}

	if Lower.ends_with(".ts")
		|| Lower.ends_with(".tsx")
		|| Lower.ends_with(".mts")
		|| Lower.ends_with(".cts")
	{
		return "TypedTypeScript";
	}

	if Lower.ends_with(".toml") {
		return "TOML";
	}

	if Lower.ends_with(".proto") {
		return "Proto";
	}

	if Lower.ends_with(".md") {
		return "Markdown";
	}

	if Lower.ends_with(".bin")
		|| Lower.ends_with(".wasm")
		|| Lower.ends_with(".redb")
	{
		return "Binary";
	}

	"Other"
}

/// Whether a producer input declares the given artifact path.
pub fn Input_Matches(Input:&str, Path:&str) -> bool {
	let Input = Input.trim();

	if Input.is_empty() {
		return false;
	}

	if Input == Path {
		return true;
	}

	let Clean = Input.trim_end_matches('/');

	if !Clean.is_empty() && Path.starts_with(&format!("{Clean}/")) {
		return true;
	}

	if Input.contains('*') {
		return crate::Validate::Check::JSON_Boundary::Pattern_Matches(
			Input, Path,
		);
	}

	false
}

/// Render one path relative to the root with forward slashes.
pub fn Relative_Path(Root:&Path, At:&Path) -> String {
	At.strip_prefix(Root).unwrap_or(At).to_string_lossy().replace('\\', "/")
}

fn Walk_Generated(
	Directory:&Path,

	Root:&Path,

	Out:&mut Vec<String>,

	Skip_Test:bool,
) {
	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Ok(File_Type) = Entry.file_type() else {
			continue;
		};

		if File_Type.is_dir() {
			let Name = Entry.file_name();

			let Name = Name.to_string_lossy();

			if matches!(
				Name.as_ref(),
				"Documentation" | "Target" | "node_modules" | ".git"
			) || Is_Transient_Directory(Name.as_ref())
				|| (Skip_Test && Name == "Test")
			{
				continue;
			}

			Walk_Generated(&Path, Root, Out, Skip_Test);
		} else if File_Type.is_file() {
			if Is_Transient_File(&Entry.file_name().to_string_lossy()) {
				continue;
			}

			Out.push(Relative_Path(Root, &Path));
		}
	}
}

fn Walk_Element_Generated(
	Directory:&Path,

	Root:&Path,

	Excluded:&[String],

	Out:&mut Vec<String>,
) {
	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Ok(File_Type) = Entry.file_type() else {
			continue;
		};

		if !File_Type.is_dir() {
			continue;
		}

		if crate::Build::Resolution::WorkspaceTopology::Member::Excludes_Path(
			Root,
			Excluded,
			&Path,
		) {
			continue;
		}

		let Name = Entry.file_name();

		let Name = Name.to_string_lossy();

		if matches!(
			Name.as_ref(),
			"Documentation" | "Target" | "node_modules" | ".git" | "Test"
		) || Is_Transient_Directory(Name.as_ref())
		{
			continue;
		}

		if Name == "Generated" {
			let mut Files:Vec<PathBuf> = Vec::new();

			Walk_Files(&Path, &mut Files);

			if Is_Authored_Generated(&Path, &Files) {
				continue;
			}

			for File in Files {
				Out.push(Relative_Path(Root, &File));
			}

			continue;
		}

		Walk_Element_Generated(&Path, Root, Excluded, Out);
	}
}

/// Whether a directory named `Generated` is authored source rather than an
/// emitted output tree: a Rust module directory with a sibling `Generated.rs`
/// index whose files carry no canonical provenance banner, or a vendored
/// `.d.ts`-only declaration tree. Such files are owned by their authored
/// module, not by a generator row.
fn Is_Authored_Generated(Directory:&Path, Files:&[PathBuf]) -> bool {
	let Module_Dir = Directory.with_file_name("Generated.rs").is_file();

	let Declaration_Only = !Files.is_empty()
		&& Files.iter().all(|File| {
			File.file_name()
				.map(|Name| Name.to_string_lossy().ends_with(".d.ts"))
				.unwrap_or(false)
		});

	if !Module_Dir && !Declaration_Only {
		return false;
	}

	!Files.iter().any(|File| {
		std::fs::read_to_string(File)
			.map(|Text| {
				Text.lines()
					.take(64)
					.any(|Line| Hosted::Provenance::Parse::Fn(Line).is_some())
			})
			.unwrap_or(false)
	})
}

fn Walk_Files(Directory:&Path, Out:&mut Vec<PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Ok(File_Type) = Entry.file_type() else {
			continue;
		};

		if File_Type.is_dir() {
			let Name = Entry.file_name();

			let Name = Name.to_string_lossy();

			if matches!(
				Name.as_ref(),
				"Documentation" | "Target" | "node_modules" | ".git"
			) || Is_Transient_Directory(Name.as_ref())
			{
				continue;
			}

			Walk_Files(&Path, Out);
		} else if File_Type.is_file() {
			if Is_Transient_File(&Entry.file_name().to_string_lossy()) {
				continue;
			}

			Out.push(Path);
		}
	}
}

/// Whether a directory name is transient write staging, never an artifact.
fn Is_Transient_Directory(Name:&str) -> bool { Name.starts_with(".staging-") }

/// Whether a file name is transient generation lock state, never an artifact.
fn Is_Transient_File(Name:&str) -> bool { Name == ".fact.lock" }
