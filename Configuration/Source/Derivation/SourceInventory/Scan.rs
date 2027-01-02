//! # Derivation::SourceInventory::Scan: canonical first-party source walk and inventory assembly
//!
//! ## Contract
//!
//! - `Snapshot(Root)` walks every `.rs` and `.ts` file under `Element`,
//!   `Substrate` and `TelemetryStack` through `Hosted::Scan::Files::Try`, reads
//!   text and digest/bytes through `Hosted::Scan::File::{Text,Digest}`, maps
//!   each file to its owning Cargo crate and module path, and refuses a file
//!   without an owning crate.
//! - Rust files are parsed through `Rust::Parse` (`syn`) and TypeScript files
//!   through `TypeScript::Parse` (OXC); parse errors, unknown declaration
//!   macros, duplicate keys and missing module targets fail closed. File,
//!   module, declaration and test rows are finalized (deterministic ordering,
//!   duplicate TypeIDs and Carrier inventory laws) by `Finalize::Snapshot`.
//! - File rows always precede module/declaration/test parsing so every module
//!   target and declaration/test path has one known file row; TSX and other
//!   extensions are outside the inventory language set.
//!
//! ## Limits
//!
//! - Scan only; generated projections and redb publication live in the root
//!   owner and `Store::Derived::SourceInventory`.

/// One scanned source file read and parsed into inventory rows.
struct Source_File {
	Relative: String,
	Crate: String,
	Module_Path: String,
	Language: Language::Enum,
	Origin: DeclarationOrigin::Enum,
	Text: String,
}

/// Derive one complete source-inventory snapshot from the Land root.
pub fn Snapshot(Root: &Path) -> Result<Snapshot::Struct, String> {
	let All_Crates = Crates::Collect(Root)?;

	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &["rs", "ts"],

		Skip_Directories: &[
			"Target",
			"target",
			"node_modules",
			".git",
			"Documentation",
			"dist",
			"build",
		],

		Refuse_Errors: true,

		..Hosted::Scan::Options::ScanOptionsRow::Empty()
	};

	let mut File_Paths: Vec<PathBuf> = Vec::new();

	for &Area in Input_Roots {
		let Area_Dir = Root.join(Area);

		if !Area_Dir.is_dir() {
			continue;
		}

		let mut Found = Hosted::Scan::Files::Try(&Area_Dir, &Options)?;

		File_Paths.append(&mut Found);
	}

	File_Paths.sort();

	let mut Files: Vec<FileRow::Struct> = Vec::new();

	let mut Sources: Vec<Source_File> = Vec::new();

	for File_Path in File_Paths {
		let Relative = Paths::Relative(Root, &File_Path);

		let Extension = File_Path
			.extension()
			.and_then(|Each| Each.to_str())
			.unwrap_or("");

		let Language_Value = match Extension {
			"rs" => Language::Enum::Rust,

			"ts" => Language::Enum::TypeScript,

			_ => continue,
		};

		let Some(Info) = Crates::Find(&All_Crates, &Relative) else {
			return Err(format!(
				"source-inventory: no Cargo.toml crate owns `{Relative}`"
			));
		};

		let Text = Hosted::Scan::File::Text(&File_Path).map_err(|Why| {
			format!("source-inventory: read `{Relative}`: {Why}")
		})?;

		let (Digest, Bytes) = Hosted::Scan::File::Digest(&File_Path)
			.map_err(|Why| format!("source-inventory: digest `{Relative}`: {Why}"))?;

		let Origin = Paths::Origin_Of(&Relative, Text.as_ref());

		let Module_Path = match Language_Value {
			Language::Enum::Rust => Paths::Module_Path_Rust(Info, &Relative),

			Language::Enum::TypeScript => Paths::Module_Path_TypeScript(Info, &Relative),
		};

		Files.push(FileRow::Struct {
			Path: Relative.clone(),
			Crate: Info.Name.clone(),
			ModulePath: Module_Path.clone(),
			Language: Language_Value,
			Origin,
			Digest,
			Bytes,
		});

		Sources.push(Source_File {
			Relative,
			Crate: Info.Name.clone(),
			Module_Path,
			Language: Language_Value,
			Origin,
			Text: Text.to_string(),
		});
	}

	let Known_Files: BBTreeSet<String> =
		Files.iter().map(|Each| Each.Path.clone()).collect();

	let mut Modules: Vec<ModuleRow::Struct> = Vec::new();

	let mut Declarations: Vec<DeclarationRow::Struct> = Vec::new();

	let mut Tests: Vec<TestRow::Struct> = Vec::new();

	for Source in Sources {
		match Source.Language {
			Language::Enum::Rust => {
				let Parsed_Rows = Rust::Parse(
					&Source.Relative,
					&Source.Crate,
					&Source.Module_Path,
					Source.Origin,
					&Source.Text,
					&Known_Files,
				)?;

				Modules.extend(Parsed_Rows.Modules);

				Declarations.extend(Parsed_Rows.Declarations);

				Tests.extend(Parsed_Rows.Tests);
			},

			Language::Enum::TypeScript => {
				let Parsed_Rows = TypeScript::Parse(
					&Source.Relative,
					&Source.Crate,
					&Source.Module_Path,
					Source.Origin,
					&Source.Text,
				)?;

				Declarations.extend(Parsed_Rows.Declarations);

				Tests.extend(Parsed_Rows.Tests);
			},
		}
	}

	Finalize::Snapshot(Files, Modules, Declarations, Tests)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use Carrier::Ontology::Migration::Entry::DeclarationOrigin;
use Carrier::Ontology::Migration::Inventory::{
	DeclarationRow,
	FileRow,
	Language,
	ModuleRow,
	Snapshot,
	TestRow,
};

use super::{Crates, Finalize, Input_Roots, Paths, Rust, TypeScript};
