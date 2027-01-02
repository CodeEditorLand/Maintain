//! # Derivation::SourceInventory::Finalize: deterministic row ordering, duplicate TypeIDs and inventory laws
//!
//! ## Contract
//!
//! - `Assemble(Parts)` sorts every fact family deterministically: files by path,
//!   modules by owning path/parent/name/line, declarations by source
//!   path/line/name before assigning stable TypeIDs (first declaration keeps
//!   `Crate::Module::Name`, collisions become `#2`, `#3`, ... in source order,
//!   then declarations sort by TypeID), tests by path/module/name/line, items by
//!   source path/line/name with the same `#n` duplicate TypeID scheme, imports
//!   and exports by path/line/name/source, crates by name, Cargo features by
//!   crate/name and Cargo targets by crate/kind/name/path.
//! - The assembled `Inventory::Snapshot::Struct` is validated through the
//!   Carrier inventory laws before it is returned; `Snapshot(Files, Modules,
//!   Declarations, Tests)` is the four-family wrapper over `Assemble` used by
//!   fixtures and older callers.
//!
//! ## Limits
//!
//! - Deterministic post-processing only; scanning and parsing live in the
//!   siblings.

/// Every row family gathered by the scan before deterministic assembly.
#[derive(Debug, Default)]
pub struct Parts {
	/// Scanned file rows.
	pub Files: Vec<FileRow::Struct>,

	/// Parsed module declaration rows.
	pub Modules: Vec<ModuleRow::Struct>,

	/// Parsed declaration rows.
	pub Declarations: Vec<DeclarationRow::Struct>,

	/// Parsed test rows.
	pub Tests: Vec<TestRow::Struct>,

	/// Parsed non-test item rows.
	pub Items: Vec<ItemRow::Struct>,

	/// Parsed import rows.
	pub Imports: Vec<ImportRow::Struct>,

	/// Parsed export rows.
	pub Exports: Vec<ExportRow::Struct>,

	/// Discovered crate owner rows.
	pub Crates: Vec<CrateRow::Struct>,

	/// Discovered Cargo feature rows.
	pub Features: Vec<CargoFeatureRow::Struct>,

	/// Discovered Cargo target rows.
	pub Targets: Vec<CargoTargetRow::Struct>,

	/// Extracted typed fact rows.
	pub Facts: Vec<FactRow::Struct>,
}

/// Assemble, order, assign duplicate TypeIDs and validate one complete snapshot.
pub fn Assemble(mut Parts: Parts) -> Result<Snapshot::Struct, String> {
	Parts.Files.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Parts.Modules.sort_by(|Left, Right| {
		Left
			.Path
			.cmp(&Right.Path)
			.then_with(|| Left.ParentModule.cmp(&Right.ParentModule))
			.then_with(|| Left.Name.cmp(&Right.Name))
			.then_with(|| Left.Line.cmp(&Right.Line))
	});

	Parts.Declarations.sort_by(|Left, Right| {
		Left
			.Path
			.cmp(&Right.Path)
			.then_with(|| Left.Line.cmp(&Right.Line))
			.then_with(|| Left.Name.cmp(&Right.Name))
			.then_with(|| Left.Declaration.As_Str().cmp(Right.Declaration.As_Str()))
	});

	let mut Counts: BBTreeMap<String, usize> = BBTreeMap::new();

	for Declaration in &mut Parts.Declarations {
		let Base = TypeID(&Declaration.Crate, &Declaration.Module, &Declaration.Name);

		let Count = Counts.entry(Base.clone()).or_insert(0);

		*Count += 1;

		Declaration.TypeID = match *Count {
			1 => Base,

			Index => format!("{Base}#{Index}"),
		};
	}

	Parts.Declarations.sort_by(|Left, Right| Left.TypeID.cmp(&Right.TypeID));

	Parts.Tests.sort_by(|Left, Right| {
		Left
			.Path
			.cmp(&Right.Path)
			.then_with(|| Left.ModulePath.cmp(&Right.ModulePath))
			.then_with(|| Left.Name.cmp(&Right.Name))
			.then_with(|| Left.Line.cmp(&Right.Line))
	});

	Parts.Items.sort_by(|Left, Right| {
		Left
			.Path
			.cmp(&Right.Path)
			.then_with(|| Left.Line.cmp(&Right.Line))
			.then_with(|| Left.Name.cmp(&Right.Name))
			.then_with(|| Left.Item.As_Str().cmp(Right.Item.As_Str()))
	});

	let mut Item_Counts: BBTreeMap<String, usize> = BBTreeMap::new();

	for Item in &mut Parts.Items {
		let Base = TypeID(&Item.Crate, &Item.Module, &Item.Name);

		let Count = Item_Counts.entry(Base.clone()).or_insert(0);

		*Count += 1;

		Item.TypeID = match *Count {
			1 => Base,

			Index => format!("{Base}#{Index}"),
		};
	}

	Parts.Items.sort_by(|Left, Right| Left.TypeID.cmp(&Right.TypeID));

	Parts.Imports.sort_by(|Left, Right| {
		Left
			.Path
			.cmp(&Right.Path)
			.then_with(|| Left.Line.cmp(&Right.Line))
			.then_with(|| Left.Name.cmp(&Right.Name))
			.then_with(|| Left.Source.cmp(&Right.Source))
	});

	Parts.Exports.sort_by(|Left, Right| {
		Left
			.Path
			.cmp(&Right.Path)
			.then_with(|| Left.Line.cmp(&Right.Line))
			.then_with(|| Left.Name.cmp(&Right.Name))
			.then_with(|| Left.Source.cmp(&Right.Source))
	});

	Parts.Crates.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	Parts.Features.sort_by(|Left, Right| {
		Left
			.Crate
			.cmp(&Right.Crate)
			.then_with(|| Left.Name.cmp(&Right.Name))
	});

	Parts.Targets.sort_by(|Left, Right| {
		Left
			.Crate
			.cmp(&Right.Crate)
			.then_with(|| Left.Kind.As_Str().cmp(Right.Kind.As_Str()))
			.then_with(|| Left.Name.cmp(&Right.Name))
			.then_with(|| Left.Path.cmp(&Right.Path))
	});

	Parts.Facts.sort_by(|Left, Right| {
		Left
			.Family
			.As_Str()
			.cmp(Right.Family.As_Str())
			.then_with(|| Left.Owner.cmp(&Right.Owner))
			.then_with(|| Left.Attribute.cmp(&Right.Attribute))
			.then_with(|| Left.Value.cmp(&Right.Value))
	});

	let Assembled = Snapshot::Struct {
		Files: Parts.Files,
		Modules: Parts.Modules,
		Declarations: Parts.Declarations,
		Tests: Parts.Tests,
		Items: Parts.Items,
		Imports: Parts.Imports,
		Exports: Parts.Exports,
		Crates: Parts.Crates,
		Features: Parts.Features,
		Targets: Parts.Targets,
		Facts: Parts.Facts,
	};

	Assembled.Validate()?;

	Ok(Assembled)
}

/// Assemble one four-family snapshot (files, modules, declarations, tests).
pub fn Snapshot(
	Files: Vec<FileRow::Struct>,
	Modules: Vec<ModuleRow::Struct>,
	Declarations: Vec<DeclarationRow::Struct>,
	Tests: Vec<TestRow::Struct>,
) -> Result<Snapshot::Struct, String> {
	Assemble(Parts { Files, Modules, Declarations, Tests, ..Parts::default() })
}

fn TypeID(Crate: &str, Module: &str, Name: &str) -> String {
	super::Paths::TypeID(Crate, Module, Name)
}

use bbtree::unsync::BBTreeMap;

use Common::Ontology::Migration::Inventory::{
	CargoFeatureRow,
	CargoTargetRow,
	CrateRow,
	DeclarationRow,
	ExportRow,
	FactRow,
	FileRow,
	ImportRow,
	ItemRow,
	ModuleRow,
	Snapshot,
	TestRow,
};
