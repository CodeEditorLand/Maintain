//! # DeriveTransport::Transport::Project::TypeShape: derive the Surface self-description feed and Ontology TypeDescriptor/TypeRegistry rows
//!
//! ## Contract
//!
//! - Catalog(LandRoot) ->
//!   Result<Common::Surface::TypeShape::DescriptionCatalog, String> scans the
//!   framework's own declarations
//!   (Element/Common/Configuration/Source/Surface.rs and Surface/**/*.rs) and
//!   derives one canonical ShapeDescription row per public
//!   struct/enum/trait/type/fn/const/mod, pub use ... as alias and core field
//!   declaration; the canonical Surface::TypeShape::DescriptionCatalog
//!   validates it.
//! - Fn(LandRoot) -> Result<Common::Notice::TypeRegistry, String> projects the
//!   same ShapeDescription rows through one typed mapping into
//!   Common::Notice::TypeDescriptor rows (TypeID = NoticeID =
//!   "TypeDescriptor:<Module>.<Name>", closed TypeFamily/TypeCategory/MetaType,
//!   multi-valued TypeRole/Capability, typed TypeField rows, Module/Source),
//!   projects them into canonical `Store::Derived` TypeDescriptor rows through
//!   `Store::Derived::Ontology::Descriptor_Row`, and derives the typed
//!   TypeRegistry read model from those canonical rows through
//!   `Store::Derived::Ontology::Registry_From_Rows`; descriptor, registry and
//!   graph laws validate the canonical rows before return.
//! - Rows(LandRoot) -> Result<Vec<Store::Derived::Row::DerivedRowType>, String>
//!   returns the same canonical TypeDescriptor derived rows after
//!   `Store::Derived::Ontology` validates every descriptor, resolved target and
//!   acyclic hierarchy/containment law.
//! - Render_Rust(LandRoot) emits the checked-in TypeDescriptorCatalog.rs
//!   projection referencing crate::Notice aliases
//!   (TypeDescriptor/TypeRegistry/TypeGraph rows).
//! - One scanner feeds both the Surface self-description catalog and the
//!   Ontology registry: no second scanner, no hand-maintained type table.
//!
//! ## Limits
//!
//! - Line/brace declaration scanner over the framework's own formatted Rust
//!   source; it records declarations and their direct members, not type-checked
//!   Rust semantics. Generated projections are refreshed by the authorized
//!   verification/regeneration phase.

use std::path::{Path, PathBuf};

use Common::{
	Notice::{
		Capability,
		MetaType,
		NoticeFacet,
		TypeCategory,
		TypeDescriptor,
		TypeDescriptorRow,
		TypeFamily,
		TypeField,
		TypeRegistry,
		TypeRole,
	},
	Surface::TypeShape::{
		DescriptionCatalog,
		ShapeDescription,
		ShapeDescriptionKind,
		ShapeDescriptionMember,
	},
};

/// Derives the framework self-description ShapeDescription catalog from its own
/// source.
pub fn Catalog(LandRoot: &Path) -> Result<DescriptionCatalog, String> {
	let Shapes = Descriptions(LandRoot)?;

	let Catalog = DescriptionCatalog::New(Shapes);

	Catalog.Validate()?;

	Ok(Catalog)
}

/// Derives the framework self-description TypeRegistry from its own source.
pub fn Fn(LandRoot: &Path) -> Result<TypeRegistry, String> {
	Store::Derived::Ontology::Registry_From_Rows(&Source_Rows(LandRoot)?)
}

/// Canonical TypeDescriptor derived rows, validated against every Ontology law.
pub fn Rows(
	LandRoot: &Path,
) -> Result<Vec<Store::Derived::Row::DerivedRowType>, String> {
	let Rows = Source_Rows(LandRoot)?;

	Store::Derived::Ontology::Validate_Rows(&Rows)?;

	Ok(Rows)
}

/// Projects the self-description catalog into canonical TypeDescriptor derived
/// rows.
fn Source_Rows(
	LandRoot: &Path,
) -> Result<Vec<Store::Derived::Row::DerivedRowType>, String> {
	let Catalog = Catalog(LandRoot)?;

	Ok(Catalog
		.Rows
		.iter()
		.map(|Shape| {
			let Descriptor = To_Descriptor(Shape);

			Store::Derived::Ontology::Descriptor_Row(&Descriptor, "")
		})
		.collect())
}

/// Projects every self-description row onto the canonical Notice<TypeShapeKind>
/// row.
pub fn Notices(
	LandRoot: &Path,
) -> Result<Vec<Common::Notice::TypeShape>, String> {
	Ok(Catalog(LandRoot)?.To_Notices())
}

/// Derives every canonical ShapeDescription row from the framework source.
fn Descriptions(LandRoot: &Path) -> Result<Vec<ShapeDescription>, String> {
	let Base = LandRoot.join("Element/Common/Configuration/Source");

	let mut Files: Vec<(String, PathBuf)> =
		vec![("Surface.rs".to_string(), Base.join("Surface.rs"))];

	Collect(&Base.join("Surface"), "Surface", &mut Files)?;

	Files.sort_by(|A, B| A.0.cmp(&B.0));

	let mut Shapes: Vec<ShapeDescription> = Vec::new();

	let mut DeclNames: std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	for (Rel, Full) in &Files {
		let Text = std::fs::read_to_string(Full)
			.map_err(|Why| format!("{}: {Why}", Full.display()))?;

		Scan(&Text, Rel, &mut Shapes, &mut DeclNames);
	}

	Shapes.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	Ok(Shapes)
}

/// Emits the checked-in Rust TypeDescriptor/TypeRegistry catalog projection.
pub fn Render_Rust(LandRoot: &Path) -> Result<String, String> {
	let Registry = Fn(LandRoot)?;

	Ok(Render_Registry(&Registry))
}

/// Renders the TypeDescriptorCatalog.rs projection from one canonical
/// TypeRegistry.
pub fn Render_Registry(Registry: &TypeRegistry) -> String {
	let Descriptors = Registry.Descriptors();

	let mut Out = String::new();

	Out.push_str("// Generated by Maintain DeriveTransport::Transport::Project::TypeShape; do not edit.\n");
	Out.push_str(
		"// Source: Element/Common/Configuration/Source/Surface/**/*.rs\n",
	);
	Out.push_str("// Schema: land.type-descriptor-catalog/1\n\n");
	Out.push_str(
		"pub const SCHEMA:&str = \"land.type-descriptor-catalog/1\";\n\n",
	);
	Out.push_str(&format!(
		"pub const COUNT:usize = {};\n\n",
		Descriptors.len()
	));
	Out.push_str("/// Every generated TypeDescriptor row (canonical Container<TypeDescriptorKind>).\npub fn Descriptors() -> Vec<crate::Notice::TypeDescriptor> {\n\tvec![\n");

	for Descriptor in &Descriptors {
		let Body = &Descriptor.Body;
		let Roles = Body
			.Roles
			.iter()
			.map(|Each| format!("crate::Notice::TypeRole::Enum::{:?}", Each))
			.collect::<Vec<_>>()
			.join(", ");
		let Capabilities = Body
			.Capabilities
			.iter()
			.map(|Each| format!("crate::Notice::Capability::Enum::{:?}", Each))
			.collect::<Vec<_>>()
			.join(", ");
		let Fields = Body.Fields.iter().map(|Field| format!("crate::Notice::TypeField {{ Name:{:?}.to_string(), Type:{:?}.to_string(), Role:crate::Notice::TypeRole::Enum::{:?}, Required:{}, Cardinality:{}, Facet:crate::Notice::NoticeFacet::Enum::Metadata }}", Field.Name, Field.Type, Field.Role, Field.Required, Field.Cardinality)).collect::<Vec<_>>().join(", ");

		Out.push_str(&format!("\t\tcrate::Notice::TypeDescriptor::From_Body({:?}.to_string(), crate::Notice::TypeDescriptorRow::Struct {{ TypeID:{:?}.to_string(), Name:{:?}.to_string(), Family:crate::Notice::TypeFamily::Enum::{:?}, Category:crate::Notice::TypeCategory::Enum::{:?}, MetaType:crate::Notice::MetaType::Enum::{:?}, Roles:vec![{}], Capabilities:vec![{}], Parents:vec![], Aliases:vec![], Fields:vec![{}], Slots:vec![], Relations:vec![], Module:{:?}.to_string(), Source:{:?}.to_string() }}),\n",
			Descriptor.NoticeID, Body.TypeID, Body.Name, Body.Family, Body.Category, Body.MetaType, Roles, Capabilities, Fields, Body.Module, Body.Source));
	}

	Out.push_str("\t]\n}\n\n");
	Out.push_str("/// Canonical TypeRegistry view over the generated descriptors.\npub fn Registry() -> crate::Notice::TypeRegistry { crate::Notice::TypeRegistry::From_Descriptors(Descriptors()) }\n\n");
	Out.push_str("/// Canonical Notice/Link TypeGraph over the generated descriptors.\npub fn TypeGraph() -> crate::Notice::TypeGraph { Registry().Graph() }\n\n");
	Out.push_str("/// Generated TypeDescriptor row count accessor.\npub fn TypeDescriptor_Count() -> usize { COUNT }\n\n");
	Out.push_str("/// Every generated TypeDescriptor row through the canonical TypeDescriptor_Rows name.\npub fn TypeDescriptor_Rows() -> Vec<crate::Notice::TypeDescriptor> { Descriptors() }\n\n");
	Out.push_str("/// Canonical row/container aliases.\npub type GeneratedTypeDescriptorRow = crate::Notice::TypeDescriptor;\npub type GeneratedTypeDescriptorContainer = crate::Notice::Container<crate::Notice::TypeDescriptorKind>;\n");

	Out
}

/// Projects one ShapeDescription row onto its canonical TypeDescriptor row.
fn To_Descriptor(Shape: &ShapeDescription) -> TypeDescriptor {
	let (Family, Category, MetaType, Roles, Capabilities) =
		Classify(Shape.Kind);

	let TypeID = format!("TypeDescriptor:{}.{}", Shape.Module, Shape.Name);

	let Fields: Vec<TypeField> = Shape
		.Members
		.iter()
		.map(|Member| {
			TypeField {
				Name: Member.Name.clone(),
				Type: match Member.Type.trim().is_empty() {
					true => String::from("Type"),
					false => Member.Type.clone(),
				},
				Role: TypeRole::Enum::Contained,
				Required: !Member.Optional,
				Cardinality: 1,
				Facet: NoticeFacet::Enum::Metadata,
			}
		})
		.collect();

	let Body = TypeDescriptorRow::Struct {
		TypeID: TypeID.clone(),
		Name: Shape.Name.clone(),
		Family,
		Category,
		MetaType,
		Roles,
		Capabilities,
		Parents: Vec::new(),
		Aliases: Vec::new(),
		Fields,
		Slots: Vec::new(),
		Relations: Vec::new(),
		Module: Shape.Module.clone(),
		Source: Shape.Source.clone(),
	};

	TypeDescriptor::From_Body(TypeID, Body)
}

/// Classification, roles and capabilities for one self-description shape kind.
fn Classify(
	Kind: ShapeDescriptionKind::Enum,
) -> (
	TypeFamily::Enum,
	TypeCategory::Enum,
	MetaType::Enum,
	Vec<TypeRole::Enum>,
	Vec<Capability::Enum>,
) {
	use ShapeDescriptionKind::Enum as Shape;
	match Kind {
		Shape::Struct => {
			(
				TypeFamily::Enum::Structure,
				TypeCategory::Enum::Structure,
				MetaType::Enum::Structure,
				vec![TypeRole::Enum::Container],
				vec![Capability::Enum::Contain, Capability::Enum::Organize],
			)
		},
		Shape::Enum => {
			(
				TypeFamily::Enum::Structure,
				TypeCategory::Enum::Collection,
				MetaType::Enum::Structure,
				vec![TypeRole::Enum::Container],
				vec![Capability::Enum::Contain, Capability::Enum::Organize],
			)
		},
		Shape::Module => {
			(
				TypeFamily::Enum::Structure,
				TypeCategory::Enum::Namespace,
				MetaType::Enum::Structure,
				vec![TypeRole::Enum::Container],
				vec![Capability::Enum::Contain, Capability::Enum::Organize],
			)
		},
		Shape::Trait => {
			(
				TypeFamily::Enum::Structure,
				TypeCategory::Enum::Schema,
				MetaType::Enum::Structure,
				vec![TypeRole::Enum::Container],
				vec![Capability::Enum::Contain, Capability::Enum::Observe],
			)
		},
		Shape::Alias => {
			(
				TypeFamily::Enum::Structure,
				TypeCategory::Enum::Schema,
				MetaType::Enum::Structure,
				vec![TypeRole::Enum::Subject],
				vec![Capability::Enum::Reference],
			)
		},
		Shape::Function => {
			(
				TypeFamily::Enum::Function,
				TypeCategory::Enum::Function,
				MetaType::Enum::Function,
				vec![TypeRole::Enum::Actor],
				vec![Capability::Enum::Generate],
			)
		},
		Shape::Constant => {
			(
				TypeFamily::Enum::Property,
				TypeCategory::Enum::Property,
				MetaType::Enum::Property,
				vec![TypeRole::Enum::Contained],
				vec![Capability::Enum::Reference],
			)
		},
		Shape::Field => {
			(
				TypeFamily::Enum::Property,
				TypeCategory::Enum::Field,
				MetaType::Enum::Property,
				vec![TypeRole::Enum::Contained],
				vec![Capability::Enum::Reference],
			)
		},
		Shape::Variant => {
			(
				TypeFamily::Enum::Property,
				TypeCategory::Enum::Property,
				MetaType::Enum::Property,
				vec![TypeRole::Enum::Contained],
				vec![Capability::Enum::Reference],
			)
		},
	}
}

fn Collect(
	Dir: &Path,
	Rel: &str,
	Out: &mut Vec<(String, PathBuf)>,
) -> Result<(), String> {
	let Entries = std::fs::read_dir(Dir)
		.map_err(|Why| format!("{}: {Why}", Dir.display()))?;

	let mut Paths: Vec<PathBuf> = Entries
		.filter_map(|Each| Each.ok().map(|Entry| Entry.path()))
		.collect();

	Paths.sort();

	for Path in Paths {
		if Path.is_dir() {
			let Name =
				Path.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

			Collect(&Path, &format!("{Rel}/{Name}"), Out)?;
		} else if Path.extension().and_then(|Each| Each.to_str()) == Some("rs")
		{
			let Name =
				Path.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

			Out.push((format!("{Rel}/{Name}"), Path));
		}
	}

	Ok(())
}

fn Ident(Text: &str) -> String {
	Text.chars()
		.take_while(|Each| Each.is_ascii_alphanumeric() || *Each == '_')
		.collect()
}

fn Strip(Line: &str) -> String {
	let mut Out = String::new();

	let mut InString = false;

	let mut InChar = false;

	let mut Escaped = false;

	let Chars: Vec<char> = Line.chars().collect();

	let mut Index = 0;

	while Index < Chars.len() {
		let Each = Chars[Index];

		if InString || InChar {
			if Escaped {
				Escaped = false;
			} else if Each == '\\' {
				Escaped = true;
			} else if InString && Each == '"' {
				InString = false;
			} else if InChar && Each == '\'' {
				InChar = false;
			}

			Index += 1;

			continue;
		}

		if Each == '"' {
			InString = true;
			Index += 1;
			continue;
		}

		if Each == '\'' && Index + 2 < Chars.len() && Chars[Index + 2] == '\'' {
			InChar = true;
			Index += 1;
			continue;
		}

		if Each == '/' && Index + 1 < Chars.len() && Chars[Index + 1] == '/' {
			break;
		}

		Out.push(Each);

		Index += 1;
	}

	Out
}

fn Scan(
	Text: &str,
	Rel: &str,
	Shapes: &mut Vec<ShapeDescription>,
	DeclNames: &mut std::collections::BTreeSet<String>,
) {
	let Base: Vec<String> = if Rel == "Surface.rs" {
		vec!["Surface".to_string()]
	} else {
		let Trimmed =
			Rel.trim_start_matches("Surface/").trim_end_matches(".rs");

		let mut Out = vec!["Surface".to_string()];

		for Part in Trimmed.split('/') {
			Out.push(Part.to_string());
		}

		Out
	};

	let Source = format!("Element/Common/Configuration/Source/{Rel}");

	let Provenance = "Maintain.DeriveTransport.Project.TypeShape@1".to_string();

	let CoreSymbols = [
		"SurfaceDescriptor",
		"SurfaceUnit",
		"FunctionalityUnit",
		"Surface",
		"Bridge",
		"Node",
		"Edge",
		"Graph",
		"Kind",
		"Relation",
		"TypeShape",
		"TypeRef",
		"OwnerGate",
		"Codec",
		"Router",
		"Scope",
		"EffectLedger",
		"Provenance",
		"Gate",
		"Measurement",
		"SurfaceMeasurement",
		"VerifiedContractUnit",
	];

	let mut ModStack: Vec<(String, i32)> = Vec::new();

	let mut Depth: i32 = 0;

	let mut StructCtx: Option<(String, i32)> = None;

	let mut EnumCtx: Option<(String, i32)> = None;

	let mut TraitCtx: Option<(String, i32)> = None;

	for Raw in Text.lines() {
		let Trimmed = Raw.trim();

		if Trimmed.is_empty() || Trimmed.starts_with("//") {
			continue;
		}

		let Clean = Strip(Raw);

		while let Some((_, D)) = ModStack.last() {
			if Depth < *D {
				ModStack.pop();
			} else {
				break;
			}
		}

		if let Some((_, D)) = &StructCtx {
			if Depth < *D {
				StructCtx = None;
			}
		}

		if let Some((_, D)) = &EnumCtx {
			if Depth < *D {
				EnumCtx = None;
			}
		}

		if let Some((_, D)) = &TraitCtx {
			if Depth < *D {
				TraitCtx = None;
			}
		}

		let ModuleDepth = ModStack.last().map(|Each| Each.1).unwrap_or(0);

		let Opens = Clean.chars().filter(|Each| *Each == '{').count() as i32;

		let Closes = Clean.chars().filter(|Each| *Each == '}').count() as i32;

		let mut Module = Base.clone();

		for (Name, _) in &ModStack {
			Module.push(Name.clone());
		}

		let ModuleName = Module.join("::");

		let Mutate = |Shapes: &mut Vec<ShapeDescription>,
		              DeclNames: &mut std::collections::BTreeSet<String>,
		              Name: &str,
		              Kind: ShapeDescriptionKind::Enum| {
			if Name.is_empty() {
				return;
			}

			let ID = format!("TypeShape:{ModuleName}.{Name}");

			if Shapes.iter().any(|Each| Each.ID == ID) {
				return;
			}

			Shapes.push(ShapeDescription {
				ID,
				Name: Name.to_string(),
				Module: ModuleName.clone(),
				Kind,
				Members: Vec::new(),
				Source: Source.clone(),
				Provenance: Provenance.clone(),
			});

			if Kind != ShapeDescriptionKind::Enum::Field {
				DeclNames.insert(Name.to_string());
			}
		};

		if Trimmed.starts_with("pub struct ") {
			let Name = Ident(&Trimmed["pub struct ".len()..]);

			Mutate(
				Shapes,
				DeclNames,
				&Name,
				ShapeDescriptionKind::Enum::Struct,
			);

			if Opens > Closes {
				StructCtx = Some((Name, Depth + 1));
			}
		} else if Trimmed.starts_with("pub enum ") {
			let Name = Ident(&Trimmed["pub enum ".len()..]);

			Mutate(Shapes, DeclNames, &Name, ShapeDescriptionKind::Enum::Enum);

			if Opens > Closes {
				EnumCtx = Some((Name, Depth + 1));
			}
		} else if Trimmed.starts_with("pub trait ") {
			let Name = Ident(&Trimmed["pub trait ".len()..]);

			Mutate(Shapes, DeclNames, &Name, ShapeDescriptionKind::Enum::Trait);

			if Opens > Closes {
				TraitCtx = Some((Name, Depth + 1));
			}
		} else if Trimmed.starts_with("pub type ") {
			let Name = Ident(&Trimmed["pub type ".len()..]);

			Mutate(Shapes, DeclNames, &Name, ShapeDescriptionKind::Enum::Alias);
		} else if Depth == ModuleDepth && Trimmed.starts_with("pub fn ") {
			let Name = Ident(&Trimmed["pub fn ".len()..]);

			Mutate(
				Shapes,
				DeclNames,
				&Name,
				ShapeDescriptionKind::Enum::Function,
			);
		} else if Depth == ModuleDepth && Trimmed.starts_with("pub const ") {
			let Name = Ident(&Trimmed["pub const ".len()..]);

			Mutate(
				Shapes,
				DeclNames,
				&Name,
				ShapeDescriptionKind::Enum::Constant,
			);
		} else if Trimmed.starts_with("pub mod ") {
			let Name = Ident(&Trimmed["pub mod ".len()..]);

			Mutate(
				Shapes,
				DeclNames,
				&Name,
				ShapeDescriptionKind::Enum::Module,
			);

			if Opens > Closes {
				ModStack.push((Name, Depth + 1));
			}
		} else if Trimmed.starts_with("pub use ")
			&& Trimmed.contains(" as ")
			&& Trimmed.trim_end().ends_with(';')
		{
			if let Some((_Head, Tail)) = Trimmed.split_once(" as ") {
				let Name = Ident(Tail.trim());

				Mutate(
					Shapes,
					DeclNames,
					&Name,
					ShapeDescriptionKind::Enum::Alias,
				);
			}
		} else if let Some((StructName, StructDepth)) = StructCtx.clone() {
			if Depth == StructDepth
				&& Trimmed.starts_with("pub ")
				&& Trimmed.contains(':')
				&& !Trimmed.starts_with("pub fn")
			{
				if let Some((Left, Right)) = Trimmed.split_once(':') {
					let Name =
						Ident(Left.trim().trim_start_matches("pub ").trim());

					let TypeText =
						Right.trim().trim_end_matches(',').trim().to_string();

					let ID = format!("TypeShape:{ModuleName}.{StructName}");

					if let Some(Shape) =
						Shapes.iter_mut().find(|Each| Each.ID == ID)
					{
						Shape.Members.push(ShapeDescriptionMember {
							Name: Name.clone(),
							Kind: ShapeDescriptionKind::Enum::Field,
							Type: TypeText.clone(),
							Optional: false,
						});
					}

					if CoreSymbols.contains(&Name.as_str())
						&& !DeclNames.contains(&Name)
						&& !Shapes.iter().any(|Each| {
							Each.Name == Name
								&& Each.Kind
									== ShapeDescriptionKind::Enum::Field
						}) {
						Mutate(
							Shapes,
							DeclNames,
							&Name,
							ShapeDescriptionKind::Enum::Field,
						);
					}
				}
			}
		} else if let Some((EnumName, EnumDepth)) = EnumCtx.clone() {
			if Depth == EnumDepth
				&& Trimmed
					.chars()
					.next()
					.map(|Each| Each.is_ascii_uppercase())
					.unwrap_or(false)
			{
				let Name = Ident(Trimmed);

				let ID = format!("TypeShape:{ModuleName}.{EnumName}");

				if let Some(Shape) =
					Shapes.iter_mut().find(|Each| Each.ID == ID)
				{
					Shape.Members.push(ShapeDescriptionMember {
						Name,
						Kind: ShapeDescriptionKind::Enum::Variant,
						Type: EnumName.clone(),
						Optional: false,
					});
				}
			}
		} else if let Some((TraitName, TraitDepth)) = TraitCtx.clone() {
			if Depth == TraitDepth {
				let (Prefix, Kind) = if Trimmed.starts_with("type ") {
					("type ", ShapeDescriptionKind::Enum::Alias)
				} else if Trimmed.starts_with("fn ") {
					("fn ", ShapeDescriptionKind::Enum::Function)
				} else if Trimmed.starts_with("const ") {
					("const ", ShapeDescriptionKind::Enum::Constant)
				} else {
					("", ShapeDescriptionKind::Enum::Alias)
				};

				if !Prefix.is_empty() {
					let Name = Ident(&Trimmed[Prefix.len()..]);

					let ID = format!("TypeShape:{ModuleName}.{TraitName}");

					if let Some(Shape) =
						Shapes.iter_mut().find(|Each| Each.ID == ID)
					{
						Shape.Members.push(ShapeDescriptionMember {
							Name,
							Kind,
							Type: Prefix.trim().to_string(),
							Optional: false,
						});
					}
				}
			}
		}

		Depth += Opens - Closes;
	}
}
