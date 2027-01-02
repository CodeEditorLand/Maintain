//! # Derivation::SourceInventory::Scan: canonical first-party source walk and inventory assembly
//!
//! ## Contract
//!
//! - `Snapshot(Root)` walks every `.rs` and `.ts` file under `Element`,
//!   `Substrate` and `TelemetryStack` through `Hosted::Scan::Files::Try`, reads
//!   text and digest/bytes through `Hosted::Scan::File::{Text,Digest}`, maps
//!   each file to its owning Cargo crate and module path, and refuses a file
//!   without an owning crate.
//! - `Snapshot_Cached(Root, State)` is the same walk with the content-addressed
//!   `Cache`: one `Cache::Request` keys each file by root, path, content
//!   digest, crate, module path, origin and the scanned file-set digest; an
//!   identical key reuses the parsed rows, a changed digest or file set reparses
//!   and replaces the entry, so stale parses are never reused. `Snapshot`
//!   delegates with a fresh cache; `Cache::Incremental` delegates with the
//!   process-global cache.
//! - Cargo crate owners and their `[features]`/`[[lib]]`/`[[bin]]`/`[[test]]`/
//!   `[[bench]]`/`[[example]]` targets are emitted from `Crates::Collect`;
//!   Rust files are parsed through `Rust::Parse` (`syn`) and TypeScript files
//!   through `TypeScript::Parse` (OXC). Parse errors, unknown declaration
//!   macros, duplicate keys and missing module targets fail closed. All row
//!   families are finalized (deterministic ordering, duplicate TypeIDs and
//!   Carrier inventory laws) by `Finalize::Assemble`.
//! - File rows always precede module/declaration/test/item/import/export
//!   parsing so every target, declaration, item and anchor path has one known
//!   file row; TSX and other extensions are outside the language set.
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
	Digest: String,
	Text: String,
}

/// Derive one complete source-inventory snapshot from the Land root.
pub fn Snapshot(Root: &Path) -> Result<Snapshot::Struct, String> {
	Snapshot_Cached(Root, &mut Cache::New())
}

/// Derive one complete snapshot reusing unchanged file parses from `State`.
pub fn Snapshot_Cached(
	Root: &Path,

	State: &mut Cache::State,
) -> Result<Snapshot::Struct, String> {
	Cache::Reset_Counts(State);

	let Root_Text = Root.to_string_lossy().replace('\\', "/");

	let All_Crates = Crates::Collect(Root)?;

	let mut Crate_Rows: Vec<CrateRow::Struct> = Vec::new();

	let mut Feature_Rows: Vec<CargoFeatureRow::Struct> = Vec::new();

	let mut Target_Rows: Vec<CargoTargetRow::Struct> = Vec::new();

	for Info in &All_Crates {
		let Lib = Info
			.Targets
			.iter()
			.find(|Each| Each.Kind == CargoTargetKind::Enum::Lib)
			.map(|Each| Each.Path.clone());

		Crate_Rows.push(CrateRow::Struct {
			Name: Info.Name.clone(),
			Dir: Info.Relative_Dir.clone(),
			SourceRoot: Info.Source_Root_Relative.clone(),
			Lib,
		});

		for Feature in &Info.Features {
			Feature_Rows.push(CargoFeatureRow::Struct {
				Crate: Info.Name.clone(),
				Name: Feature.Name.clone(),
				Default: Feature.Default,
			});
		}

		for Target in &Info.Targets {
			Target_Rows.push(CargoTargetRow::Struct {
				Crate: Info.Name.clone(),
				Name: Target.Name.clone(),
				Kind: Target.Kind,
				Path: Target.Path.clone(),
			});
		}
	}

	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &["rs", "ts"],

		Skip_Directories: Hosted::Scan::Policies::Policy::Source_Tree.Skip_Directories(),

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
			Digest: Digest.clone(),
			Bytes,
		});

		Sources.push(Source_File {
			Relative,
			Crate: Info.Name.clone(),
			Module_Path,
			Language: Language_Value,
			Origin,
			Digest,
			Text: Text.to_string(),
		});
	}

	let Known_Files: BBTreeSet<String> =
		Files.iter().map(|Each| Each.Path.clone()).collect();

	let Known_Files_Digest = Hosted::Digest::Bytes::Fn(
		Files
			.iter()
			.map(|Each| Each.Path.as_str())
			.collect::<Vec<&str>>()
			.join("\n")
			.as_bytes(),
	);

	let mut Modules: Vec<ModuleRow::Struct> = Vec::new();

	let mut Declarations: Vec<DeclarationRow::Struct> = Vec::new();

	let mut Tests: Vec<TestRow::Struct> = Vec::new();

	let mut Items: Vec<ItemRow::Struct> = Vec::new();

	let mut Imports: Vec<ImportRow::Struct> = Vec::new();

	let mut Exports: Vec<ExportRow::Struct> = Vec::new();

	let mut Fact_Rows: Vec<FactRow::Struct> = Vec::new();

	for Source in Sources {
		Fact_Rows.extend(Generated::Facts(
			&Source.Relative,
			&Source.Crate,
			&Source.Module_Path,
			Source.Language,
			Source.Origin,
			&Source.Text,
		));

		Fact_Rows.extend(Docs::Facts(
			&Source.Relative,
			&Source.Crate,
			&Source.Module_Path,
			Source.Language,
			Source.Origin,
			&Source.Text,
		));

		let Request = Cache::Request {
			Root: Root_Text.clone(),
			Path: Source.Relative.clone(),
			Digest: Source.Digest.clone(),
			Crate: Source.Crate.clone(),
			Module_Path: Source.Module_Path.clone(),
			Origin: Source.Origin,
			Known_Files_Digest: Known_Files_Digest.clone(),
		};

		let Facts = match Cache::Take(State, &Request) {
			Some(Cached) => {
				State.Reused += 1;

				Cached
			},

			None => {
				let Parsed = match Source.Language {
					Language::Enum::Rust => {
						let Parsed = Rust::Parse(
							&Source.Relative,
							&Source.Crate,
							&Source.Module_Path,
							Source.Origin,
							&Source.Text,
							&Known_Files,
						)?;

						Cache::Facts {
							Modules: Parsed.Modules,
							Declarations: Parsed.Declarations,
							Tests: Parsed.Tests,
							Items: Parsed.Items,
							Imports: Parsed.Imports,
							Exports: Parsed.Exports,
							Facts: Parsed.Facts,
						}
					},

					Language::Enum::TypeScript => {
						let Parsed = TypeScript::Parse(
							&Source.Relative,
							&Source.Crate,
							&Source.Module_Path,
							Source.Origin,
							&Source.Text,
						)?;

						Cache::Facts {
							Modules: Vec::new(),
							Declarations: Parsed.Declarations,
							Tests: Parsed.Tests,
							Items: Parsed.Items,
							Imports: Parsed.Imports,
							Exports: Parsed.Exports,
							Facts: Parsed.Facts,
						}
					},
				};

				Cache::Put(State, Request, Parsed.clone());

				State.Parsed += 1;

				Parsed
			},
		};

		Modules.extend(Facts.Modules);

		Declarations.extend(Facts.Declarations);

		Tests.extend(Facts.Tests);

		Items.extend(Facts.Items);

		Imports.extend(Facts.Imports);

		Exports.extend(Facts.Exports);

		Fact_Rows.extend(Facts.Facts);
	}

	Finalize::Assemble(Finalize::Parts {
		Files,
		Modules,
		Declarations,
		Tests,
		Items,
		Imports,
		Exports,
		Crates: Crate_Rows,
		Features: Feature_Rows,
		Targets: Target_Rows,
		Facts: Fact_Rows,
	})
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use Common::Ontology::Migration::Entry::DeclarationOrigin;
use Common::Ontology::Migration::Inventory::{
	CargoFeatureRow,
	CargoTargetKind,
	CargoTargetRow,
	CrateRow,
	DeclarationRow,
	ExportRow,
	FactRow,
	FileRow,
	ImportRow,
	ItemRow,
	Language,
	ModuleRow,
	Snapshot,
	TestRow,
};

use super::{Cache, Crates, Docs, Finalize, Generated, Input_Roots, Paths, Rust, TypeScript};
