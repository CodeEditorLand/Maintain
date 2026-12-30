//! # DeriveTransport::Transport::Project::TypeShape: derive the Surface framework's own TypeShape/ShapeCatalog
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> Result<Common::Surface::TypeShape::ShapeCatalog, String>`
//!   scans the framework's own declarations (`Element/Common/Configuration/Source/Surface.rs`
//!   and `Surface/**/*.rs`) and derives one `TypeShape` row per public
//!   `struct`/`enum`/`trait`/`type`/`fn`/`const`/`mod`, `pub use ... as` alias
//!   and core field (`Scope`, `Provenance`) declaration. No hand-maintained
//!   shape table exists; the catalog is derived from the framework source and
//!   validated against the closed `CoreType` taxonomy in
//!   `Common::Surface::TypeShape`.
//! - `Describe(LandRoot)` projects the catalog to `SurfaceDescriptor` rows
//!   (`BuildDerivation`/`Derivation`, family `SurfaceSelf`); `Render_Rust`/
//!   `Render_Ts` emit the checked-in catalog projections from the same rows.
//!
//! ## Limits
//!
//! - Line/brace declaration scanner over the framework's own formatted Rust
//!   source; it records declarations and their direct members, not type-checked
//!   Rust semantics. Generated projections are refreshed by the authorized
//!   verification/regeneration phase.

/// Derives the framework self-description catalog from its own source.
pub fn Fn(LandRoot:&Path) -> Result<Common::Surface::TypeShape::ShapeCatalog, String> {
	let Base = LandRoot.join("Element/Common/Configuration/Source");

	let mut Files:Vec<(String, PathBuf)> = vec![("Surface.rs".to_string(), Base.join("Surface.rs"))];

	Collect(&Base.join("Surface"), "Surface", &mut Files)?;

	Files.sort_by(|A, B| A.0.cmp(&B.0));

	let mut Shapes:Vec<Common::Surface::TypeShape::TypeShape> = Vec::new();

	let mut DeclNames:std::collections::BTreeSet<String> = std::collections::BTreeSet::new();

	for (Rel, Full) in &Files {
		let Text = std::fs::read_to_string(Full).map_err(|Why| format!("{}: {Why}", Full.display()))?;

		Scan(&Text, Rel, &mut Shapes, &mut DeclNames);
	}

	Ok(Common::Surface::TypeShape::ShapeCatalog::New(Shapes))
}

/// Derives the catalog and projects its `SurfaceDescriptor` rows.
pub fn Describe(LandRoot:&Path) -> Result<Vec<Common::Surface::Descriptor::Struct>, String> {
	Ok(Fn(LandRoot)?.Describe())
}

/// Emits the checked-in Rust catalog projection.
pub fn Render_Rust(LandRoot:&Path) -> Result<String, String> {
	Ok(Fn(LandRoot)?.Render_Rust())
}

/// Emits the checked-in TypeScript catalog projection.
pub fn Render_Ts(LandRoot:&Path) -> Result<String, String> {
	Ok(Fn(LandRoot)?.Render_Ts())
}

fn Collect(Dir:&Path, Rel:&str, Out:&mut Vec<(String, PathBuf)>) -> Result<(), String> {
	let Entries = std::fs::read_dir(Dir).map_err(|Why| format!("{}: {Why}", Dir.display()))?;

	let mut Paths:Vec<PathBuf> = Entries.filter_map(|Each| Each.ok().map(|Entry| Entry.path())).collect();

	Paths.sort();

	for Path in Paths {
		if Path.is_dir() {
			let Name = Path.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

			Collect(&Path, &format!("{Rel}/{Name}"), Out)?;
		} else if Path.extension().and_then(|Each| Each.to_str()) == Some("rs") {
			let Name = Path.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

			Out.push((format!("{Rel}/{Name}"), Path));
		}
	}

	Ok(())
}

fn Ident(Text:&str) -> String {
	Text.chars().take_while(|Each| Each.is_ascii_alphanumeric() || *Each == '_').collect()
}

fn Strip(Line:&str) -> String {
	let mut Out = String::new();

	let mut InString = false;

	let mut InChar = false;

	let mut Escaped = false;

	let Chars:Vec<char> = Line.chars().collect();

	let mut Index = 0;

	while Index < Chars.len() {
		let Each = Chars[Index];

		if InString || InChar {
			if Escaped { Escaped = false; }
			else if Each == '\\' { Escaped = true; }
			else if InString && Each == '"' { InString = false; }
			else if InChar && Each == '\'' { InChar = false; }

			Index += 1;

			continue;
		}

		if Each == '"' { InString = true; Index += 1; continue; }

		if Each == '\'' && Index + 2 < Chars.len() && Chars[Index + 2] == '\'' { InChar = true; Index += 1; continue; }

		if Each == '/' && Index + 1 < Chars.len() && Chars[Index + 1] == '/' { break; }

		Out.push(Each);

		Index += 1;
	}

	Out
}

fn Scan(
	Text:&str,
	Rel:&str,
	Shapes:&mut Vec<Common::Surface::TypeShape::TypeShape>,
	DeclNames:&mut std::collections::BTreeSet<String>,
) {
	let Base:Vec<String> = if Rel == "Surface.rs" {
		vec!["Surface".to_string()]
	} else {
		let Trimmed = Rel.trim_start_matches("Surface/").trim_end_matches(".rs");

		let mut Out = vec!["Surface".to_string()];

		for Part in Trimmed.split('/') { Out.push(Part.to_string()); }

		Out
	};

	let Source = format!("Element/Common/Configuration/Source/{Rel}");

	let Provenance = "Maintain.DeriveTransport.Project.TypeShape@1".to_string();

	let CoreSymbols = [
		"SurfaceDescriptor", "SurfaceUnit", "FunctionalityUnit", "Surface", "Bridge", "Node", "Edge", "Graph", "Kind", "Relation", "TypeShape", "TypeRef", "OwnerGate", "Codec", "Router", "Scope", "EffectLedger", "Provenance", "Gate", "Measurement", "SurfaceMeasurement", "VerifiedContractUnit",
	];

	let mut ModStack:Vec<(String, i32)> = Vec::new();

	let mut Depth:i32 = 0;

	let mut StructCtx:Option<(String, i32)> = None;

	let mut EnumCtx:Option<(String, i32)> = None;

	let mut TraitCtx:Option<(String, i32)> = None;

	for Raw in Text.lines() {
		let Trimmed = Raw.trim();

		if Trimmed.is_empty() || Trimmed.starts_with("//") { continue; }

		let Clean = Strip(Raw);

		while let Some((_, D)) = ModStack.last() { if Depth < *D { ModStack.pop(); } else { break; } }

		if let Some((_, D)) = &StructCtx { if Depth < *D { StructCtx = None; } }

		if let Some((_, D)) = &EnumCtx { if Depth < *D { EnumCtx = None; } }

		if let Some((_, D)) = &TraitCtx { if Depth < *D { TraitCtx = None; } }

		let ModuleDepth = ModStack.last().map(|Each| Each.1).unwrap_or(0);

		let Opens = Clean.chars().filter(|Each| *Each == '{').count() as i32;

		let Closes = Clean.chars().filter(|Each| *Each == '}').count() as i32;

		let mut Module = Base.clone();

		for (Name, _) in &ModStack { Module.push(Name.clone()); }

		let ModuleName = Module.join("::");

		let Mutate = |Shapes:&mut Vec<Common::Surface::TypeShape::TypeShape>,
		              DeclNames:&mut std::collections::BTreeSet<String>,
		              Name:&str,
		              Kind:Common::Surface::TypeShape::TypeKind::Enum,
		              Members:Vec<Common::Surface::TypeShape::TypeMember>,
		              TypeText:&str| {
			let ID = format!("TypeShape:{ModuleName}.{Name}");

			if Shapes.iter().any(|Each| Each.ID == ID) { return; }

			Shapes.push(Common::Surface::TypeShape::TypeShape {
				ID,
				Name:Name.to_string(),
				Module:ModuleName.clone(),
				Kind,
				Members,
				Source:Source.clone(),
				Provenance:Provenance.clone(),
			});

			if Kind != Common::Surface::TypeShape::TypeKind::Enum::Field { DeclNames.insert(Name.to_string()); }
		};

		if Trimmed.starts_with("pub struct ") {
			let Name = Ident(&Trimmed["pub struct ".len()..]);

			Mutate(Shapes, DeclNames, &Name, Common::Surface::TypeShape::TypeKind::Enum::Struct, Vec::new(), "");

			if Opens > Closes { StructCtx = Some((Name, Depth + 1)); }
		} else if Trimmed.starts_with("pub enum ") {
			let Name = Ident(&Trimmed["pub enum ".len()..]);

			Mutate(Shapes, DeclNames, &Name, Common::Surface::TypeShape::TypeKind::Enum::Enum, Vec::new(), "");

			if Opens > Closes { EnumCtx = Some((Name, Depth + 1)); }
		} else if Trimmed.starts_with("pub trait ") {
			let Name = Ident(&Trimmed["pub trait ".len()..]);

			Mutate(Shapes, DeclNames, &Name, Common::Surface::TypeShape::TypeKind::Enum::Trait, Vec::new(), "");

			if Opens > Closes { TraitCtx = Some((Name, Depth + 1)); }
		} else if Trimmed.starts_with("pub type ") {
			let Name = Ident(&Trimmed["pub type ".len()..]);

			let TypeText = Trimmed.split_once('=').map(|Each| Each.1.trim().trim_end_matches(';').to_string()).unwrap_or_default();

			Mutate(Shapes, DeclNames, &Name, Common::Surface::TypeShape::TypeKind::Enum::Alias, Vec::new(), &TypeText);
		} else if Depth == ModuleDepth && Trimmed.starts_with("pub fn ") {
			let Name = Ident(&Trimmed["pub fn ".len()..]);

			Mutate(Shapes, DeclNames, &Name, Common::Surface::TypeShape::TypeKind::Enum::Function, Vec::new(), "");
		} else if Depth == ModuleDepth && Trimmed.starts_with("pub const ") {
			let Name = Ident(&Trimmed["pub const ".len()..]);

			Mutate(Shapes, DeclNames, &Name, Common::Surface::TypeShape::TypeKind::Enum::Constant, Vec::new(), "");
		} else if Trimmed.starts_with("pub mod ") {
			let Name = Ident(&Trimmed["pub mod ".len()..]);

			Mutate(Shapes, DeclNames, &Name, Common::Surface::TypeShape::TypeKind::Enum::Module, Vec::new(), "");

			if Opens > Closes { ModStack.push((Name, Depth + 1)); }
		} else if Trimmed.starts_with("pub use ") && Trimmed.contains(" as ") && Trimmed.trim_end().ends_with(';') {
			if let Some((Head, Tail)) = Trimmed.split_once(" as ") {
				let Name = Ident(Tail.trim());

				let TypeText = Head.trim_start_matches("pub use ").trim();

				Mutate(Shapes, DeclNames, &Name, Common::Surface::TypeShape::TypeKind::Enum::Alias, Vec::new(), TypeText);
			}
		} else if let Some((StructName, StructDepth)) = StructCtx.clone() {
			if Depth == StructDepth && Trimmed.starts_with("pub ") && Trimmed.contains(':') && !Trimmed.starts_with("pub fn") {
				if let Some((Left, Right)) = Trimmed.split_once(':') {
					let Name = Ident(Left.trim().trim_start_matches("pub ").trim());

					let TypeText = Right.trim().trim_end_matches(',').trim().to_string();

					if let Some(Shape) = Shapes.iter_mut().find(|Each| Each.Name == StructName && Each.Module == ModuleName) {
						Shape.Members.push(Common::Surface::TypeShape::TypeMember { Name:Name.clone(), Kind:Common::Surface::TypeShape::TypeKind::Enum::Field, Type:TypeText.clone(), Optional:false });
					}

					if CoreSymbols.contains(&Name.as_str()) && !DeclNames.contains(&Name) && !Shapes.iter().any(|Each| Each.Name == Name && Each.Kind == Common::Surface::TypeShape::TypeKind::Enum::Field) {
						Mutate(Shapes, DeclNames, &Name, Common::Surface::TypeShape::TypeKind::Enum::Field, Vec::new(), &TypeText);
					}
				}
			}
		} else if let Some((EnumName, EnumDepth)) = EnumCtx.clone() {
			if Depth == EnumDepth && Trimmed.chars().next().map(|Each| Each.is_ascii_uppercase()).unwrap_or(false) {
				let Name = Ident(Trimmed);

				if let Some(Shape) = Shapes.iter_mut().find(|Each| Each.Name == EnumName && Each.Module == ModuleName) {
					Shape.Members.push(Common::Surface::TypeShape::TypeMember { Name:Name.clone(), Kind:Common::Surface::TypeShape::TypeKind::Enum::Variant, Type:EnumName.clone(), Optional:false });
				}
			}
		} else if let Some((TraitName, TraitDepth)) = TraitCtx.clone() {
			if Depth == TraitDepth {
				let (Prefix, Kind) = if Trimmed.starts_with("type ") {
					("type ", Common::Surface::TypeShape::TypeKind::Enum::Alias)
				} else if Trimmed.starts_with("fn ") {
					("fn ", Common::Surface::TypeShape::TypeKind::Enum::Function)
				} else if Trimmed.starts_with("const ") {
					("const ", Common::Surface::TypeShape::TypeKind::Enum::Constant)
				} else {
					("", Common::Surface::TypeShape::TypeKind::Enum::Alias)
				};

				if !Prefix.is_empty() {
					let Name = Ident(&Trimmed[Prefix.len()..]);

					if let Some(Shape) = Shapes.iter_mut().find(|Each| Each.Name == TraitName && Each.Module == ModuleName) {
						Shape.Members.push(Common::Surface::TypeShape::TypeMember { Name, Kind, Type:Prefix.trim().to_string(), Optional:false });
					}
				}
			}
		}

		Depth += Opens - Closes;
	}
}

use std::path::{Path, PathBuf};