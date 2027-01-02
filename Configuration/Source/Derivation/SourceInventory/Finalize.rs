//! # Derivation::SourceInventory::Finalize: deterministic row ordering, duplicate TypeIDs and inventory laws
//!
//! ## Contract
//!
//! - `Snapshot` sorts files by path, modules by owning path/parent/name/line,
//!   declarations by source path/line/name before assigning stable TypeIDs:
//!   the first declaration keeps `Crate::Module::Name`, deterministic
//!   collisions become `#2`, `#3`, ... in source order, then declarations sort
//!   by TypeID; tests sort by path/module/name/line.
//! - The assembled `Inventory::Snapshot::Struct` is validated through the
//!   Carrier inventory laws before it is returned.
//!
//! ## Limits
//!
//! - Deterministic post-processing only; scanning and parsing live in the
//!   siblings.

/// Assemble, order, assign duplicate TypeIDs and validate one snapshot.
pub fn Snapshot(
	mut Files: Vec<FileRow::Struct>,

	mut Modules: Vec<ModuleRow::Struct>,

	mut Declarations: Vec<DeclarationRow::Struct>,

	mut Tests: Vec<TestRow::Struct>,
) -> Result<Snapshot::Struct, String> {
	Files.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Modules.sort_by(|Left, Right| {
		Left
			.Path
			.cmp(&Right.Path)
			.then_with(|| Left.ParentModule.cmp(&Right.ParentModule))
			.then_with(|| Left.Name.cmp(&Right.Name))
			.then_with(|| Left.Line.cmp(&Right.Line))
	});

	Declarations.sort_by(|Left, Right| {
		Left
			.Path
			.cmp(&Right.Path)
			.then_with(|| Left.Line.cmp(&Right.Line))
			.then_with(|| Left.Name.cmp(&Right.Name))
			.then_with(|| Left.Declaration.As_Str().cmp(Right.Declaration.As_Str()))
	});

	let mut Counts: BBTreeMap<String, usize> = BBTreeMap::new();

	for Declaration in &mut Declarations {
		let Base = TypeID(&Declaration.Crate, &Declaration.Module, &Declaration.Name);

		let Count = Counts.entry(Base.clone()).or_insert(0);

		*Count += 1;

		Declaration.TypeID = match *Count {
			1 => Base,

			Index => format!("{Base}#{Index}"),
		};
	}

	Declarations.sort_by(|Left, Right| Left.TypeID.cmp(&Right.TypeID));

	Tests.sort_by(|Left, Right| {
		Left
			.Path
			.cmp(&Right.Path)
			.then_with(|| Left.ModulePath.cmp(&Right.ModulePath))
			.then_with(|| Left.Name.cmp(&Right.Name))
			.then_with(|| Left.Line.cmp(&Right.Line))
	});

	let Assembled = Snapshot::Struct { Files, Modules, Declarations, Tests };

	Assembled.Validate()?;

	Ok(Assembled)
}

fn TypeID(Crate: &str, Module: &str, Name: &str) -> String {
	super::Paths::TypeID(Crate, Module, Name)
}

use bbtree::unsync::BBTreeMap;

use Carrier::Ontology::Migration::Inventory::{DeclarationRow, FileRow, ModuleRow, Snapshot, TestRow};
