//! # Derive::DTO: the Common DTO family and Mountain classification models
//!
//! ## Contract
//!
//! - `Read_Families(<LandRoot>) -> Result<Family_Manifest, String>`: parse
//!   `Element/Common/Configuration/DTO.json` (schema `1`, families with a
//!   source file, non-empty unique `Structs` and the Sky/Mountain output
//!   paths).
//! - `Read_Classification(<LandRoot>) -> Result<Classification, String>`: parse
//!   `Element/Mountain/Configuration/DTO.json` (schema `1`, `Mapped`, `Pending`
//!   and `Allow` rows).
//! - `Fn(<LandRoot>) -> Result<Project, String>`: derive every Common DTO item
//!   from the family source trees, resolve each manifest `Structs` name to its
//!   declared item (including nested modules and the wire enum the
//!   `DefineTargets!` macro expands), and return the typed family model.
//! - `Common_Target(<Project>, <Family::DTO::Path>) -> Result<&Item_Model,
//!   String>`: resolve one Mapped target to its Common item.
//! - `Mountain_Item(<LandRoot>, <Path>, <Struct>) -> Result<Mountain_Item,
//!   String>`: read one mapped Mountain serde type and return its Rust and wire
//!   field/variant names.
//! - `Mountain_Sites(<LandRoot>) -> Vec<(String, String)>`: scan every serde
//!   derive site under `Element/Mountain/Configuration/Source`.
//! - `MUST` derive the field names from the Rust source, never from a second
//!   list (mechanism: `syn` over the manifest's family sources).
//! - Refuses a manifest name that resolves to no item, an ambiguous name, a
//!   duplicate TS name and an unreadable source (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Parses the family sources with `syn`; macro-generated items are read only
//!   for the `DefineTargets!` wire table, not arbitrary macros.
//! - `#[cfg(test)]` modules are skipped; a type that only exists in a test
//!   module is not a DTO.
//! - A type path that names no known item maps to `unknown` in the generated
//!   TypeScript instead of failing the generator; the parity gate checks the
//!   Mapped targets.
//!
//! Because: the Common family manifest names the DTOs, the Rust source owns
//! their fields, and one derivation feeds the Sky declarations, the Mountain
//! aliases and the parity gate.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use quote::ToTokens;
use regex::Regex;
use serde::Deserialize;
use syn::{
	Attribute,
	Fields,
	GenericArgument,
	Item,
	Lit,
	LitStr,
	PathArguments,
	Type,
	parse::Parser as _,
};
use walkdir::WalkDir;

/// The Common family manifest path.
pub const Family_Manifest_Path:&str = "Element/Common/Configuration/DTO.json";

/// The Mountain classification manifest path.
pub const Classification_Path:&str = "Element/Mountain/Configuration/DTO.json";

/// The Mountain serde site source root.
pub const Mountain_Source_Root:&str = "Element/Mountain/Configuration/Source";

/// One Common DTO family in `DTO.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct Family {
	/// Family module name (`Workspace`, `LanguageFeature`, ...).
	pub Name:String,

	/// The family's DTO declaration file, repo-relative.
	pub Source:String,

	/// DTO data types relative to `Family::DTO`.
	pub Structs:Vec<String>,

	/// Planned generated outputs for Sky and Mountain.
	pub Outputs:Outputs,
}

/// The generated output paths of one family.
#[derive(Debug, Clone, Deserialize)]
pub struct Outputs {
	/// Sky TypeScript declaration path.
	pub Sky:String,

	/// Mountain Rust module path.
	pub Mountain:String,
}

/// The Common family manifest.
#[derive(Debug, Clone, Deserialize)]
pub struct Family_Manifest {
	/// Manifest schema version.
	pub Schema:u32,

	/// Declared DTO families.
	pub Families:Vec<Family>,
}

/// One Mountain wire type already mapped to a Common DTO.
#[derive(Debug, Clone, Deserialize)]
pub struct Mapped {
	/// Mountain source path, repo-relative.
	pub Path:String,

	/// The serde-derived Rust item name.
	pub Struct:String,

	/// The Common target (`Family::DTO::Struct`).
	pub Common:String,

	/// Migration mode (`Alias` or `Adapt`).
	pub Mode:String,
}

/// One Mountain wire type still waiting for a Common DTO.
#[derive(Debug, Clone, Deserialize)]
pub struct Pending {
	/// Mountain source path, repo-relative.
	pub Path:String,

	/// The serde-derived Rust item name.
	pub Struct:String,

	/// The Common DTO family the shape belongs to.
	pub Family:String,

	/// The missing Common shape.
	pub Missing:String,

	/// The Common owner that will add the shape.
	pub Owner:String,
}

/// One Mountain-internal serde type that stays authored.
#[derive(Debug, Clone, Deserialize)]
pub struct Allow {
	/// Mountain source path, repo-relative.
	pub Path:String,

	/// The serde-derived Rust item name.
	pub Struct:String,

	/// Why the type is not a wire DTO.
	pub Reason:String,
}

/// The Mountain classification manifest.
#[derive(Debug, Clone, Deserialize)]
pub struct Classification {
	/// Manifest schema version.
	pub Schema:u32,

	/// Wire types mapped to a Common DTO.
	pub Mapped:Vec<Mapped>,

	/// Wire types that still need a Common DTO.
	pub Pending:Vec<Pending>,

	/// Internal state/config serde types that stay authored.
	pub Allow:Vec<Allow>,
}

/// The TypeScript shape of one resolved Rust type.
#[derive(Debug, Clone)]
pub enum Ts_Shape {
	/// `string`.
	String,

	/// `number`.
	Number,

	/// `boolean`.
	Bool,

	/// `unknown`.
	Unknown,

	/// `null`.
	Null,

	/// `T[]`.
	Array(Box<Ts_Shape>),

	/// `[A, B]`.
	Tuple(Vec<Ts_Shape>),

	/// `Record<string, T>`.
	Record(Box<Ts_Shape>),

	/// A named DTO item in a family.
	Named {
		/// Owning family.
		Family:String,

		/// Generated TypeScript name.
		Name:String,
	},

	/// `A | B`.
	Union(Vec<Ts_Shape>),

	/// `T | null`.
	Nullable(Box<Ts_Shape>),
}

/// One serialized struct field.
#[derive(Debug, Clone)]
pub struct Field_Model {
	/// The Rust field name.
	pub Rust_Name:String,

	/// The serialized wire name.
	pub Wire_Name:String,

	/// Whether the field is omitted when absent (`skip_serializing_if`).
	pub Optional:bool,

	/// Whether the field serializes as `null` when absent.
	pub Nullable:bool,

	/// Whether the field flattens another struct into this shape.
	pub Flatten:bool,

	/// The resolved TypeScript shape of the field value.
	pub Type:Ts_Shape,
}

/// One enum variant.
#[derive(Debug, Clone)]
pub struct Variant_Model {
	/// The Rust variant name.
	pub Rust_Name:String,

	/// The serialized wire name.
	pub Wire_Name:String,

	/// The payload shape of a data-carrying variant.
	pub Payload:Option<Ts_Shape>,
}

/// The declaration class of one DTO item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item_Kind {
	/// A struct or transparent wrapper.
	Struct,

	/// An enum.
	Enum,
}

/// One derived Common DTO item.
#[derive(Debug, Clone)]
pub struct Item_Model {
	/// Owning family.
	pub Family:String,

	/// Qualified path relative to the family DTO root.
	pub Key:String,

	/// Generated TypeScript declaration name.
	pub Name:String,

	/// Struct or enum.
	pub Kind:Item_Kind,

	/// Serialized fields, flatten expanded.
	pub Fields:Vec<Field_Model>,

	/// Enum variants.
	pub Variants:Vec<Variant_Model>,

	/// The inner shape of a `#[serde(transparent)]` wrapper.
	pub Inner:Option<Ts_Shape>,

	/// Whether the enum carries an internal serde tag.
	pub Tagged:bool,
}

/// One derived Common DTO family.
#[derive(Debug, Clone)]
pub struct Family_Model {
	/// Family module name.
	pub Name:String,

	/// The Sky and Mountain output paths.
	pub Outputs:Outputs,

	/// The family items in declaration order.
	pub Items:Vec<Item_Model>,

	/// Cross-family TypeScript imports: `(family, name)`.
	pub Imports:Vec<(String, String)>,
}

/// The derived Common DTO project.
#[derive(Debug, Clone)]
pub struct Project {
	/// Families in manifest order.
	pub Families:Vec<Family_Model>,

	/// The Mountain classification.
	pub Classification:Classification,
}

/// One mapped Mountain serde item with its Rust and wire names.
#[derive(Debug, Clone)]
pub struct Mountain_Item {
	/// `Struct` or `Enum`.
	pub Kind:Item_Kind,

	/// Declared Rust field names (skipped fields excluded).
	pub Rust_Fields:Vec<String>,

	/// Serialized wire field names.
	pub Wire_Fields:Vec<String>,

	/// Declared Rust variant names (skipped variants excluded).
	pub Rust_Variants:Vec<String>,

	/// Serialized wire variant names.
	pub Wire_Variants:Vec<String>,
}

/// Read and validate the Common family manifest.
///
/// # Errors
///
/// Returns the read or parse error, or a structural refusal.
pub fn Read_Families(LandRoot:&Path) -> Result<Family_Manifest, String> {
	let At = LandRoot.join(Family_Manifest_Path);

	let Text = std::fs::read_to_string(&At)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	let Manifest:Family_Manifest = serde_json::from_str(&Text)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	if Manifest.Schema != 1 {
		return Err(format!(
			"{}: schema {} is not 1",
			At.display(),
			Manifest.Schema
		));
	}

	let mut Names:BTreeSet<&str> = BTreeSet::new();

	for Family in &Manifest.Families {
		if Family.Name.is_empty() || Family.Source.is_empty() {
			return Err(format!(
				"{}: family has an empty name or source",
				At.display()
			));
		}

		if !Names.insert(Family.Name.as_str()) {
			return Err(format!(
				"{}: duplicate family `{}`",
				At.display(),
				Family.Name
			));
		}

		if !LandRoot.join(&Family.Source).is_file() {
			return Err(format!(
				"{}: family `{}` source `{}` is missing",
				At.display(),
				Family.Name,
				Family.Source
			));
		}

		if Family.Structs.is_empty() {
			return Err(format!(
				"{}: family `{}` declares no structs",
				At.display(),
				Family.Name
			));
		}

		if Family.Outputs.Sky.is_empty() || Family.Outputs.Mountain.is_empty() {
			return Err(format!(
				"{}: family `{}` has an empty output path",
				At.display(),
				Family.Name
			));
		}
	}

	Ok(Manifest)
}

/// Read the Mountain classification manifest.
///
/// # Errors
///
/// Returns the read or parse error.
pub fn Read_Classification(LandRoot:&Path) -> Result<Classification, String> {
	let At = LandRoot.join(Classification_Path);

	let Text = std::fs::read_to_string(&At)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	let Manifest:Classification = serde_json::from_str(&Text)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	if Manifest.Schema != 1 {
		return Err(format!(
			"{}: schema {} is not 1",
			At.display(),
			Manifest.Schema
		));
	}

	Ok(Manifest)
}

/// The serde attributes of one item, field or variant.
#[derive(Debug, Clone, Default)]
struct Serde_Info {
	Rename:Option<String>,

	Rename_All:Option<String>,

	Skip:bool,

	Skip_Serializing:bool,

	Skip_Serializing_If:Option<String>,

	Flatten:bool,

	Transparent:bool,

	Tagged:bool,
}

/// Parse the serde attributes of one attribute list.
fn Parse_Serde(Attrs:&[Attribute]) -> Serde_Info {
	let mut Info = Serde_Info::default();

	for Attr in Attrs {
		if !Attr.path().is_ident("serde") {
			continue;
		}

		let _ = Attr.parse_nested_meta(|Meta| {
			let Name = Meta
				.path
				.segments
				.last()
				.map(|Each| Each.ident.to_string())
				.unwrap_or_default();

			match Name.as_str() {
				"rename" => {
					if let Ok(Value) = Meta.value() {
						if let Ok(Lit) = Value.parse::<LitStr>() {
							Info.Rename = Some(Lit.value());
						}
					}
				},

				"rename_all" => {
					if let Ok(Value) = Meta.value() {
						if let Ok(Lit) = Value.parse::<LitStr>() {
							Info.Rename_All = Some(Lit.value());
						}
					}
				},

				"skip" => Info.Skip = true,

				"skip_serializing" => Info.Skip_Serializing = true,

				"skip_serializing_if" => {
					if let Ok(Value) = Meta.value() {
						if let Ok(Lit) = Value.parse::<LitStr>() {
							Info.Skip_Serializing_If = Some(Lit.value());
						}
					}
				},

				"flatten" => Info.Flatten = true,

				"transparent" => Info.Transparent = true,

				"tag" => {
					Info.Tagged = true;

					if let Ok(Value) = Meta.value() {
						let _ = Value.parse::<LitStr>();
					}
				},

				"default" => {
					if let Ok(Value) = Meta.value() {
						let _ = Value.parse::<LitStr>();
					}
				},

				"with" | "serialize_with" | "deserialize_with" | "alias"
				| "content" => {
					if let Ok(Value) = Meta.value() {
						let _ = Value.parse::<LitStr>();
					}
				},

				_ => {},
			}

			Ok(())
		});
	}

	Info
}

/// The serde `PascalCase` field rule.
fn Pascal_Field(Text:&str) -> String {
	let mut Out = String::new();

	let mut Capitalize = true;

	for Each in Text.chars() {
		if Each == '_' {
			Capitalize = true;
		} else if Capitalize {
			Out.push(Each.to_ascii_uppercase());

			Capitalize = false;
		} else {
			Out.push(Each);
		}
	}

	Out
}

/// The serde `snake_case` variant rule.
fn Snake_Variant(Text:&str) -> String {
	let mut Out = String::new();

	for (Index, Each) in Text.char_indices() {
		if Index > 0 && Each.is_uppercase() {
			Out.push('_');
		}

		Out.push(Each.to_ascii_lowercase());
	}

	Out
}

/// Lower the first character of `Text`.
fn Lower_First(Text:&str) -> String {
	let mut Chars = Text.chars();

	match Chars.next() {
		Some(First) => First.to_ascii_lowercase().to_string() + Chars.as_str(),

		None => String::new(),
	}
}

/// Apply a serde field rename rule.
fn Wire_Field(Name:&str, Rule:Option<&str>) -> String {
	match Rule {
		Some("UPPERCASE") => Name.to_ascii_uppercase(),

		Some("PascalCase") => Pascal_Field(Name),

		Some("camelCase") => Lower_First(&Pascal_Field(Name)),

		Some("SCREAMING_SNAKE_CASE") => Name.to_ascii_uppercase(),

		Some("kebab-case") => Name.replace('_', "-"),

		Some("SCREAMING-KEBAB-CASE") => {
			Name.replace('_', "-").to_ascii_uppercase()
		},

		_ => Name.to_string(),
	}
}

/// Apply a serde variant rename rule.
fn Wire_Variant(Name:&str, Rule:Option<&str>) -> String {
	match Rule {
		Some("lowercase") => Name.to_ascii_lowercase(),

		Some("UPPERCASE") => Name.to_ascii_uppercase(),

		Some("camelCase") => Lower_First(Name),

		Some("snake_case") => Snake_Variant(Name),

		Some("SCREAMING_SNAKE_CASE") => {
			Snake_Variant(Name).to_ascii_uppercase()
		},

		Some("kebab-case") => Snake_Variant(Name).replace('_', "-"),

		Some("SCREAMING-KEBAB-CASE") => {
			Snake_Variant(Name).replace('_', "-").to_ascii_uppercase()
		},

		_ => Name.to_string(),
	}
}

/// A Rust type reduced to the shapes the generator maps.
#[derive(Debug, Clone)]
enum Raw_Type {
	/// A path with its generic type arguments.
	Path(Vec<String>, Vec<Raw_Type>),

	/// A tuple.
	Tuple(Vec<Raw_Type>),

	/// A reference.
	Ref(Box<Raw_Type>),

	/// A slice.
	Slice(Box<Raw_Type>),

	/// An array.
	Array(Box<Raw_Type>),

	/// An unsupported type.
	Other,
}

/// Reduce one `syn::Type` to a `Raw_Type`.
fn Raw_Type_Of(Type:&Type) -> Raw_Type {
	match Type {
		Type::Path(Path) => {
			let Segments:Vec<String> = Path
				.path
				.segments
				.iter()
				.map(|Each| Each.ident.to_string())
				.collect();

			let mut Args:Vec<Raw_Type> = Vec::new();

			if let Some(Last) = Path.path.segments.last() {
				if let PathArguments::AngleBracketed(Bracketed) =
					&Last.arguments
				{
					for Each in &Bracketed.args {
						if let GenericArgument::Type(Inner) = Each {
							Args.push(Raw_Type_Of(Inner));
						}
					}
				}
			}

			Raw_Type::Path(Segments, Args)
		},

		Type::Reference(Reference) => {
			Raw_Type::Ref(Box::new(Raw_Type_Of(&Reference.elem)))
		},

		Type::Tuple(Tuple) => {
			Raw_Type::Tuple(Tuple.elems.iter().map(Raw_Type_Of).collect())
		},

		Type::Slice(Slice) => {
			Raw_Type::Slice(Box::new(Raw_Type_Of(&Slice.elem)))
		},

		Type::Array(Array) => {
			Raw_Type::Array(Box::new(Raw_Type_Of(&Array.elem)))
		},

		Type::Paren(Paren) => Raw_Type_Of(&Paren.elem),

		Type::Group(Group) => Raw_Type_Of(&Group.elem),

		_ => Raw_Type::Other,
	}
}

/// One parsed field before type resolution.
#[derive(Debug, Clone)]
struct Raw_Field {
	Name:String,

	Wire_Name:String,

	Optional:bool,

	Nullable:bool,

	Flatten:bool,

	Type:Raw_Type,
}

/// One parsed variant before type resolution.
#[derive(Debug, Clone)]
struct Raw_Variant {
	Name:String,

	Wire_Name:String,

	Payload:Option<Raw_Type>,
}

/// One parsed item before type resolution.
#[derive(Debug, Clone)]
struct Raw_Item {
	Family:String,

	Key:String,

	Module:Vec<String>,

	Name:String,

	Kind:Item_Kind,

	Fields:Vec<Raw_Field>,

	Variants:Vec<Raw_Variant>,

	Transparent:bool,

	Tagged:bool,
}

/// One parsed family before type resolution.
#[derive(Debug, Clone)]
struct Raw_Family {
	Name:String,

	Outputs:Outputs,

	Items:Vec<Raw_Item>,

	Imports:BTreeMap<String, BTreeMap<String, Vec<String>>>,
}

/// Whether an item carries `#[cfg(test)]`.
fn Is_Test(Attrs:&[Attribute]) -> bool {
	Attrs.iter().any(|Attr| {
		Attr.path().is_ident("cfg")
			&& Attr.to_token_stream().to_string().contains("test")
	})
}

/// Resolve a `use` path prefix to normalized segments.
fn Normalize_Use(Prefix:&[String], Module:&[String]) -> Vec<String> {
	if Prefix.is_empty() {
		return Vec::new();
	}

	if Prefix[0] == "crate" {
		return Prefix[1..].to_vec();
	}

	if Prefix[0] == "self" {
		let mut Out = Module.to_vec();

		Out.extend(Prefix[1..].iter().cloned());

		return Out;
	}

	if Prefix[0] == "super" {
		let mut Depth = 0usize;

		while Depth < Prefix.len() && Prefix[Depth] == "super" {
			Depth += 1;
		}

		let mut Out = Module[..Module.len().saturating_sub(Depth)].to_vec();

		Out.extend(Prefix[Depth..].iter().cloned());

		return Out;
	}

	Prefix.to_vec()
}

/// Flatten one `use` tree into alias -> normalized path.
fn Flatten_Use_Tree(
	Tree:&syn::UseTree,

	Prefix:&[String],

	Module:&[String],

	Out:&mut BTreeMap<String, Vec<String>>,
) {
	match Tree {
		syn::UseTree::Path(Path) => {
			let mut Next = Prefix.to_vec();

			Next.push(Path.ident.to_string());

			Flatten_Use_Tree(&Path.tree, &Next, Module, Out);
		},

		syn::UseTree::Name(Name) => {
			let mut Full = Prefix.to_vec();

			Full.push(Name.ident.to_string());

			let Normalized = Normalize_Use(&Full, Module);

			Out.insert(Name.ident.to_string(), Normalized);
		},

		syn::UseTree::Rename(Rename) => {
			let mut Full = Prefix.to_vec();

			Full.push(Rename.ident.to_string());

			let Normalized = Normalize_Use(&Full, Module);

			Out.insert(Rename.rename.to_string(), Normalized);
		},

		syn::UseTree::Group(Group) => {
			for Each in &Group.items {
				Flatten_Use_Tree(Each, Prefix, Module, Out);
			}
		},

		syn::UseTree::Glob(_) => {},
	}
}

/// One parsed wire pair of the `DefineTargets!` macro.
struct Wire_Pair {
	Variant:syn::Ident,

	Arrow:syn::Token![=>],

	Wire:LitStr,
}

impl syn::parse::Parse for Wire_Pair {
	fn parse(Input:syn::parse::ParseStream) -> syn::Result<Self> {
		Ok(Self {
			Variant:Input.parse()?,

			Arrow:Input.parse()?,

			Wire:Input.parse()?,
		})
	}
}

/// Parse one `DefineTargets!` macro body into a unit enum's wire variants.
fn Macro_Wire_Variants(Tokens:proc_macro2::TokenStream) -> Vec<Raw_Variant> {
	type List = syn::punctuated::Punctuated<Wire_Pair, syn::Token![,]>;

	match List::parse_terminated.parse2(Tokens) {
		Ok(Pairs) => {
			Pairs
				.into_iter()
				.map(|Each| {
					let Name = Each.Variant.to_string();

					let Wire = Each.Wire.value();

					Raw_Variant { Name, Wire_Name:Wire, Payload:None }
				})
				.collect()
		},

		Err(_) => Vec::new(),
	}
}

/// Parse one Rust source file into the current family item list.
fn Parse_File(
	Family:&str,

	File:&Path,

	Dir:&Path,

	Module:&[String],

	Items:&mut Vec<Raw_Item>,

	Imports:&mut BTreeMap<String, BTreeMap<String, Vec<String>>>,

	Depth:usize,
) {
	if Depth > 24 {
		return;
	}

	let Ok(Text) = std::fs::read_to_string(File) else {
		return;
	};

	let Ok(Parsed) = syn::parse_file(&Text) else {
		return;
	};

	for Item in &Parsed.items {
		match Item {
			Item::Use(Use) => {
				let Module_Imports =
					Imports.entry(Module.join("::")).or_default();

				Flatten_Use_Tree(&Use.tree, &[], Module, Module_Imports);
			},

			_ => {},
		}
	}

	for Item in &Parsed.items {
		match Item {
			Item::Struct(Struct) => {
				if Is_Test(&Struct.attrs) {
					continue;
				}

				let Serde = Parse_Serde(&Struct.attrs);

				let Name = Struct.ident.to_string();

				let mut Key = Module.to_vec();

				Key.push(Name.clone());

				let mut Fields:Vec<Raw_Field> = Vec::new();

				if let Fields::Named(Named) = &Struct.fields {
					for Field in &Named.named {
						let Some(Ident) = &Field.ident else {
							continue;
						};

						let Field_Serde = Parse_Serde(&Field.attrs);

						if Field_Serde.Skip || Field_Serde.Skip_Serializing {
							continue;
						}

						let Rust_Name = Ident.to_string();

						let Wire_Name =
							Field_Serde.Rename.clone().unwrap_or_else(|| {
								Wire_Field(
									&Rust_Name,
									Serde.Rename_All.as_deref(),
								)
							});

						let Raw = Raw_Type_Of(&Field.ty);

						let (Type, Optional, Nullable) = Unwrap_Option(
							Raw,
							Field_Serde.Skip_Serializing_If.as_deref(),
						);

						Fields.push(Raw_Field {
							Name:Rust_Name,
							Wire_Name,
							Optional,
							Nullable,
							Flatten:Field_Serde.Flatten,
							Type,
						});
					}
				}

				Items.push(Raw_Item {
					Family:Family.to_string(),
					Key:Key.join("::"),
					Module:Module.to_vec(),
					Name,
					Kind:Item_Kind::Struct,
					Fields,
					Variants:Vec::new(),
					Transparent:Serde.Transparent,
					Tagged:Serde.Tagged,
				});
			},

			Item::Enum(Enum) => {
				if Is_Test(&Enum.attrs) {
					continue;
				}

				let Serde = Parse_Serde(&Enum.attrs);

				let Name = Enum.ident.to_string();

				let mut Key = Module.to_vec();

				Key.push(Name.clone());

				let mut Variants:Vec<Raw_Variant> = Vec::new();

				for Variant in &Enum.variants {
					let Variant_Serde = Parse_Serde(&Variant.attrs);

					if Variant_Serde.Skip || Variant_Serde.Skip_Serializing {
						continue;
					}

					let Rust_Name = Variant.ident.to_string();

					let Wire_Name =
						Variant_Serde.Rename.clone().unwrap_or_else(|| {
							Wire_Variant(
								&Rust_Name,
								Serde.Rename_All.as_deref(),
							)
						});

					let Payload = match &Variant.fields {
						Fields::Unnamed(Unnamed) => {
							Unnamed
								.unnamed
								.first()
								.map(|Each| Raw_Type_Of(&Each.ty))
						},

						_ => None,
					};

					Variants.push(Raw_Variant {
						Name:Rust_Name,
						Wire_Name,
						Payload,
					});
				}

				Items.push(Raw_Item {
					Family:Family.to_string(),
					Key:Key.join("::"),
					Module:Module.to_vec(),
					Name,
					Kind:Item_Kind::Enum,
					Fields:Vec::new(),
					Variants,
					Transparent:false,
					Tagged:Serde.Tagged,
				});
			},

			Item::Mod(Mod) => {
				if Is_Test(&Mod.attrs) {
					continue;
				}

				let Name = Mod.ident.to_string();

				if Name == "Test" || Name == "Tests" {
					continue;
				}

				let mut Next = Module.to_vec();

				Next.push(Name.clone());

				if let Some((_, Content)) = &Mod.content {
					let Next_Dir = Dir.join(&Name);

					for Child in Content {
						match Child {
							Item::Struct(Struct) => {
								if Is_Test(&Struct.attrs) {
									continue;
								}

								let Serde = Parse_Serde(&Struct.attrs);

								let Item_Name = Struct.ident.to_string();

								let mut Key = Next.clone();

								Key.push(Item_Name.clone());

								let mut Fields:Vec<Raw_Field> = Vec::new();

								if let Fields::Named(Named) = &Struct.fields {
									for Field in &Named.named {
										let Some(Ident) = &Field.ident else {
											continue;
										};

										let Field_Serde =
											Parse_Serde(&Field.attrs);

										if Field_Serde.Skip
											|| Field_Serde.Skip_Serializing
										{
											continue;
										}

										let Rust_Name = Ident.to_string();

										let Wire_Name = Field_Serde
											.Rename
											.clone()
											.unwrap_or_else(|| {
												Wire_Field(
													&Rust_Name,
													Serde.Rename_All.as_deref(),
												)
											});

										let Raw = Raw_Type_Of(&Field.ty);

										let (Type, Optional, Nullable) =
											Unwrap_Option(
												Raw,
												Field_Serde
													.Skip_Serializing_If
													.as_deref(),
											);

										Fields.push(Raw_Field {
											Name:Rust_Name,
											Wire_Name,
											Optional,
											Nullable,
											Flatten:Field_Serde.Flatten,
											Type,
										});
									}
								}

								Items.push(Raw_Item {
									Family:Family.to_string(),
									Key:Key.join("::"),
									Module:Next.clone(),
									Name:Item_Name,
									Kind:Item_Kind::Struct,
									Fields,
									Variants:Vec::new(),
									Transparent:Serde.Transparent,
									Tagged:Serde.Tagged,
								});
							},

							Item::Enum(Enum) => {
								if Is_Test(&Enum.attrs) {
									continue;
								}

								let Serde = Parse_Serde(&Enum.attrs);

								let Item_Name = Enum.ident.to_string();

								let mut Key = Next.clone();

								Key.push(Item_Name.clone());

								let mut Variants:Vec<Raw_Variant> = Vec::new();

								for Variant in &Enum.variants {
									let Variant_Serde =
										Parse_Serde(&Variant.attrs);

									if Variant_Serde.Skip
										|| Variant_Serde.Skip_Serializing
									{
										continue;
									}

									let Rust_Name = Variant.ident.to_string();

									let Wire_Name = Variant_Serde
										.Rename
										.clone()
										.unwrap_or_else(|| {
											Wire_Variant(
												&Rust_Name,
												Serde.Rename_All.as_deref(),
											)
										});

									let Payload = match &Variant.fields {
										Fields::Unnamed(Unnamed) => {
											Unnamed.unnamed.first().map(
												|Each| Raw_Type_Of(&Each.ty),
											)
										},

										_ => None,
									};

									Variants.push(Raw_Variant {
										Name:Rust_Name,
										Wire_Name,
										Payload,
									});
								}

								Items.push(Raw_Item {
									Family:Family.to_string(),
									Key:Key.join("::"),
									Module:Next.clone(),
									Name:Item_Name,
									Kind:Item_Kind::Enum,
									Fields:Vec::new(),
									Variants,
									Transparent:false,
									Tagged:Serde.Tagged,
								});
							},

							Item::Macro(Macro) => {
								let Last = Macro
									.mac
									.path
									.segments
									.last()
									.map(|Each| Each.ident.to_string())
									.unwrap_or_default();

								if Last != "DefineTargets" {
									continue;
								}

								let Variants = Macro_Wire_Variants(
									Macro.mac.tokens.clone(),
								);

								if Variants.is_empty() {
									continue;
								}

								let mut Key = Next.clone();

								Key.push(String::from("Enum"));

								Items.push(Raw_Item {
									Family:Family.to_string(),
									Key:Key.join("::"),
									Module:Next.clone(),
									Name:String::from("Enum"),
									Kind:Item_Kind::Enum,
									Fields:Vec::new(),
									Variants,
									Transparent:false,
									Tagged:false,
								});
							},

							Item::Use(Use) => {
								let Imports =
									Imports.entry(Next.join("::")).or_default();

								Flatten_Use_Tree(
									&Use.tree,
									&[],
									&Next,
									Imports,
								);
							},

							_ => {},
						}
					}

					let _ = Next_Dir;
				} else {
					let Candidate_File = Dir.join(format!("{Name}.rs"));

					let Candidate_Mod = Dir.join(&Name).join("mod.rs");

					let Next_Dir = Dir.join(&Name);

					if Candidate_File.is_file() {
						Parse_File(
							Family,
							&Candidate_File,
							&Next_Dir,
							&Next,
							Items,
							Imports,
							Depth + 1,
						);
					} else if Candidate_Mod.is_file() {
						Parse_File(
							Family,
							&Candidate_Mod,
							&Next_Dir,
							&Next,
							Items,
							Imports,
							Depth + 1,
						);
					}
				}
			},

			_ => {},
		}
	}
}

/// Unwrap `Option<T>` and report its optional/nullable treatment.
fn Unwrap_Option(Raw:Raw_Type, Skip_If:Option<&str>) -> (Raw_Type, bool, bool) {
	if let Raw_Type::Path(Segments, Args) = &Raw {
		if Segments.len() == 1 && Segments[0] == "Option" && Args.len() == 1 {
			let Optional = matches!(Skip_If, Some("Option::is_none"));

			return (Args[0].clone(), Optional, !Optional);
		}
	}

	(Raw, false, false)
}

/// Resolve a type path to one derived item.
fn Resolve_Item(
	All:&BTreeMap<(String, String), String>,

	Family:&str,

	Module:&[String],

	Imports:&BTreeMap<String, Vec<String>>,

	Segments:&[String],

	Depth:usize,
) -> Option<(String, String)> {
	if Depth > 16 {
		return None;
	}

	if Segments.is_empty() {
		return None;
	}

	let Join = |Parts:&[String]| Parts.join("::");

	// A `use` alias substitutes its normalized path.
	if let Some(Target) = Imports.get(&Segments[0]) {
		let mut Full = Target.clone();

		Full.extend(Segments[1..].iter().cloned());

		if Full != Segments {
			return Resolve_Item(
				All,
				Family,
				Module,
				Imports,
				&Full,
				Depth + 1,
			);
		}
	}

	if Segments[0] == "crate" {
		let Rest = &Segments[1..];

		if Rest.len() >= 3 && Rest[1] == "DTO" {
			let Family = &Rest[0];

			let Key = Join(&Rest[2..]);

			if All.contains_key(&(Family.clone(), Key.clone())) {
				return Some((Family.clone(), Key));
			}
		}

		if Rest.len() >= 2 {
			let Family = &Rest[0];

			let Key = Join(&Rest[1..]);

			if All.contains_key(&(Family.clone(), Key.clone())) {
				return Some((Family.clone(), Key));
			}
		}

		return None;
	}

	// Relative to the current module or one of its parents.
	for Depth in (0..=Module.len()).rev() {
		let mut Candidate = Module[..Depth].to_vec();

		Candidate.extend(Segments.iter().cloned());

		let Key = Join(&Candidate);

		if All.contains_key(&(Family.to_string(), Key.clone())) {
			return Some((Family.to_string(), Key));
		}
	}

	// Any item in the family whose key ends with the path.
	let Suffix = Join(Segments);

	let Matches:Vec<(String, String)> = All
		.keys()
		.filter(|(Each_Family, Key)| {
			Each_Family == Family
				&& (Key == &Suffix || Key.ends_with(&format!("::{Suffix}")))
		})
		.cloned()
		.collect();

	if Matches.len() == 1 {
		return Some(Matches[0].clone());
	}

	// A fully qualified `Family::DTO::Path` reference.
	if Segments.len() >= 3 && Segments[1] == "DTO" {
		let Family = &Segments[0];

		let Key = Join(&Segments[2..]);

		if All.contains_key(&(Family.clone(), Key.clone())) {
			return Some((Family.clone(), Key));
		}
	}

	None
}

/// Resolve one raw type to its TypeScript shape.
fn Resolve_Type(
	Raw:&Raw_Type,

	Family:&str,

	Module:&[String],

	Imports:&BTreeMap<String, Vec<String>>,

	All:&BTreeMap<(String, String), String>,
) -> Ts_Shape {
	match Raw {
		Raw_Type::Ref(Inner)
		| Raw_Type::Slice(Inner)
		| Raw_Type::Array(Inner) => {
			let Shape = Resolve_Type(Inner, Family, Module, Imports, All);

			match Raw {
				Raw_Type::Ref(_) => Shape,

				_ => Ts_Shape::Array(Box::new(Shape)),
			}
		},

		Raw_Type::Tuple(Elements) => {
			Ts_Shape::Tuple(
				Elements
					.iter()
					.map(|Each| {
						Resolve_Type(Each, Family, Module, Imports, All)
					})
					.collect(),
			)
		},

		Raw_Type::Other => Ts_Shape::Unknown,

		Raw_Type::Path(Segments, Args) => {
			let Last = Segments.last().map(String::as_str).unwrap_or_default();

			let Inner = |Index:usize| -> Ts_Shape {
				Args.get(Index)
					.map(|Each| {
						Resolve_Type(Each, Family, Module, Imports, All)
					})
					.unwrap_or(Ts_Shape::Unknown)
			};

			match Last {
				"Option" => Inner(0),

				"Vec" | "VecDeque" | "HashSet" | "BTreeSet" => {
					Ts_Shape::Array(Box::new(Inner(0)))
				},

				"HashMap" | "BTreeMap" | "IndexMap" => {
					Ts_Shape::Record(Box::new(Inner(1)))
				},

				"Box" | "Arc" | "Rc" | "Cow" | "RefCell" | "Mutex"
				| "RwLock" => Inner(0),

				"Result" => Ts_Shape::Unknown,

				"String" | "str" | "Url" | "PathBuf" | "OsString" | "OsStr" => {
					Ts_Shape::String
				},

				"bool" => Ts_Shape::Bool,

				"u8" | "u16" | "u32" | "u64" | "u128" | "usize" | "i8"
				| "i16" | "i32" | "i64" | "i128" | "isize" | "f32" | "f64" => {
					Ts_Shape::Number
				},

				"Value" => Ts_Shape::Unknown,

				"()" => Ts_Shape::Null,

				_ => {
					if let Some((Target_Family, Key)) =
						Resolve_Item(All, Family, Module, Imports, Segments, 0)
					{
						let Name = All
							.get(&(Target_Family.clone(), Key))
							.cloned()
							.unwrap_or_else(|| String::from("unknown"));

						Ts_Shape::Named { Family:Target_Family, Name }
					} else {
						Ts_Shape::Unknown
					}
				},
			}
		},
	}
}

/// Find the item index one manifest name names in one family.
fn Find_Manifest_Item(Items:&[Raw_Item], Name:&str) -> Result<usize, String> {
	if let Some(Index) = Items.iter().position(|Each| Each.Key == Name) {
		return Ok(Index);
	}

	let Parts:Vec<&str> = Name.split("::").collect();

	let Final = *Parts.last().unwrap_or(&Name);

	let Prefix = if Parts.len() > 1 {
		Some(Parts[..Parts.len() - 1].join("::"))
	} else {
		None
	};

	let Matches:Vec<usize> = Items
		.iter()
		.enumerate()
		.filter(|(_, Each)| {
			let Segments:Vec<&str> = Each.Key.split("::").collect();

			if Segments.last().copied() != Some(Final) {
				return false;
			}

			match &Prefix {
				Some(Prefix) => Each.Key.starts_with(&format!("{Prefix}::")),

				None => true,
			}
		})
		.map(|(Index, _)| Index)
		.collect();

	if Matches.len() == 1 {
		return Ok(Matches[0]);
	}

	if Matches.len() > 1 {
		return Err(format!(
			"manifest DTO `{Name}` is ambiguous: {}",
			Matches
				.iter()
				.map(|Index| Items[*Index].Key.clone())
				.collect::<Vec<_>>()
				.join(", ")
		));
	}

	Err(format!("manifest DTO `{Name}` resolves to no declared item"))
}

/// Parse every family tree into raw items.
fn Parse_Families(
	LandRoot:&Path,

	Manifest:&Family_Manifest,
) -> Result<Vec<Raw_Family>, String> {
	let mut Out:Vec<Raw_Family> = Vec::new();

	for Family in &Manifest.Families {
		let File = LandRoot.join(&Family.Source);

		let Dir = match File.file_stem().and_then(|Each| Each.to_str()) {
			Some(Stem) => {
				File.parent().unwrap_or_else(|| Path::new("")).join(Stem)
			},

			None => {
				File.parent().unwrap_or_else(|| Path::new("")).to_path_buf()
			},
		};

		let mut Items:Vec<Raw_Item> = Vec::new();

		let mut Imports:BTreeMap<String, BTreeMap<String, Vec<String>>> =
			BTreeMap::new();

		Parse_File(&Family.Name, &File, &Dir, &[], &mut Items, &mut Imports, 0);

		if Items.is_empty() {
			return Err(format!(
				"family `{}` declares no DTO items",
				Family.Name
			));
		}

		Out.push(Raw_Family {
			Name:Family.Name.clone(),
			Outputs:Family.Outputs.clone(),
			Items,
			Imports,
		});
	}

	Ok(Out)
}

/// Derive the Common DTO project and the Mountain classification.
///
/// # Errors
///
/// Returns the manifest, source parse, name resolution or duplicate-name
/// refusal.
pub fn Fn(LandRoot:&Path) -> Result<Project, String> {
	let Manifest = Read_Families(LandRoot)?;

	let Classification = Read_Classification(LandRoot)?;

	let Raw = Parse_Families(LandRoot, &Manifest)?;

	// Assign one TypeScript name per item, driven by the manifest names.
	let mut Names:BTreeMap<(String, String), String> = BTreeMap::new();

	for (Family, Raw_Family) in Manifest.Families.iter().zip(Raw.iter()) {
		let mut Used:BTreeMap<String, String> = BTreeMap::new();

		let mut Assigned:BTreeMap<usize, String> = BTreeMap::new();

		for Name in &Family.Structs {
			let Index = Find_Manifest_Item(&Raw_Family.Items, Name)?;

			let Ts_Name = Name.replace("::", "_");

			if let Some(Other) = Used.insert(Ts_Name.clone(), Name.clone()) {
				return Err(format!(
					"family `{}` TS name `{Ts_Name}` collides between `{Other}` and `{Name}`",
					Family.Name
				));
			}

			Assigned.insert(Index, Ts_Name);
		}

		for (Index, Item) in Raw_Family.Items.iter().enumerate() {
			let Ts_Name = match Assigned.get(&Index) {
				Some(Name) => Name.clone(),

				None => Item.Key.replace("::", "_"),
			};

			if !Assigned.contains_key(&Index) {
				if let Some(Other) =
					Used.insert(Ts_Name.clone(), Item.Key.clone())
				{
					return Err(format!(
						"family `{}` TS name `{Ts_Name}` collides between `{Other}` and `{}`",
						Family.Name, Item.Key
					));
				}
			}

			Names.insert((Item.Family.clone(), Item.Key.clone()), Ts_Name);
		}
	}

	// Resolve every item's field and variant types.
	let mut Families:Vec<Family_Model> = Vec::new();

	for Raw_Family in &Raw {
		let mut Items:Vec<Item_Model> = Vec::new();

		let mut Imports:BTreeSet<(String, String)> = BTreeSet::new();

		for Item in &Raw_Family.Items {
			let Module_Key = Item.Module.join("::");

			let Module_Imports = Raw_Family
				.Imports
				.get(&Module_Key)
				.cloned()
				.unwrap_or_default();

			let Name = Names
				.get(&(Item.Family.clone(), Item.Key.clone()))
				.cloned()
				.unwrap_or_else(|| Item.Key.replace("::", "_"));

			let Fields:Vec<Field_Model> = Item
				.Fields
				.iter()
				.map(|Field| {
					let Type = Resolve_Type(
						&Field.Type,
						&Item.Family,
						&Item.Module,
						&Module_Imports,
						&Names,
					);

					Field_Model {
						Rust_Name:Field.Name.clone(),
						Wire_Name:Field.Wire_Name.clone(),
						Optional:Field.Optional,
						Nullable:Field.Nullable,
						Flatten:Field.Flatten,
						Type,
					}
				})
				.collect();

			let Variants:Vec<Variant_Model> = Item
				.Variants
				.iter()
				.map(|Variant| {
					Variant_Model {
						Rust_Name:Variant.Name.clone(),
						Wire_Name:Variant.Wire_Name.clone(),
						Payload:Variant.Payload.as_ref().map(|Each| {
							Resolve_Type(
								Each,
								&Item.Family,
								&Item.Module,
								&Module_Imports,
								&Names,
							)
						}),
					}
				})
				.collect();

			let Inner = match (Item.Transparent, Fields.first()) {
				(true, Some(Field)) => Some(Field.Type.clone()),

				_ => None,
			};

			for Field in &Fields {
				Collect_Imports(&Field.Type, &Item.Family, &mut Imports);
			}

			for Variant in &Variants {
				if let Some(Payload) = &Variant.Payload {
					Collect_Imports(Payload, &Item.Family, &mut Imports);
				}
			}

			Items.push(Item_Model {
				Family:Item.Family.clone(),
				Key:Item.Key.clone(),
				Name,
				Kind:Item.Kind,
				Fields,
				Variants,
				Inner,
				Tagged:Item.Tagged,
			});
		}

		Families.push(Family_Model {
			Name:Raw_Family.Name.clone(),
			Outputs:Raw_Family.Outputs.clone(),
			Items,
			Imports:Imports.into_iter().collect(),
		});
	}

	// Expand flattened fields: a `#[serde(flatten)]` field's target struct
	// contributes its fields at the flatten position.
	Expand_Flatten(&mut Families);

	Ok(Project { Families, Classification })
}

/// Record every cross-family named reference.
fn Collect_Imports(
	Shape:&Ts_Shape,

	Own:&str,

	Out:&mut BTreeSet<(String, String)>,
) {
	match Shape {
		Ts_Shape::Named { Family, Name } => {
			if Family != Own {
				Out.insert((Family.clone(), Name.clone()));
			}
		},

		Ts_Shape::Array(Inner)
		| Ts_Shape::Record(Inner)
		| Ts_Shape::Nullable(Inner) => Collect_Imports(Inner, Own, Out),

		Ts_Shape::Tuple(Items) | Ts_Shape::Union(Items) => {
			for Each in Items {
				Collect_Imports(Each, Own, Out);
			}
		},

		_ => {},
	}
}

/// Expand `#[serde(flatten)]` fields in every family struct.
fn Expand_Flatten(Families:&mut [Family_Model]) {
	let Snapshot:Vec<Family_Model> = Families.to_vec();

	for Family in Families.iter_mut() {
		let Lookup = |Target_Family:&str,

		              Target_Name:&str|
		 -> Option<Vec<Field_Model>> {
			let Source =
				Snapshot.iter().find(|Each| Each.Name == Target_Family)?;

			let Item =
				Source.Items.iter().find(|Each| Each.Name == Target_Name)?;

			Some(Item.Fields.clone())
		};

		for Item in Family.Items.iter_mut() {
			if !Item.Fields.iter().any(|Each| Each.Flatten) {
				continue;
			}

			let mut Expanded:Vec<Field_Model> = Vec::new();

			for Field in &Item.Fields {
				if !Field.Flatten {
					Expanded.push(Field.clone());

					continue;
				}

				let Fields = match &Field.Type {
					Ts_Shape::Named { Family, Name } => Lookup(Family, Name),

					_ => None,
				};

				match Fields {
					Some(Fields) => {
						for Each in Fields {
							Expanded.push(Each);
						}
					},

					None => Expanded.push(Field.clone()),
				}
			}

			Item.Fields = Expanded;
		}
	}
}

/// Resolve one Mapped `Common` target (`Family::DTO::Path`).
///
/// # Errors
///
/// Returns a message when the target is malformed or names no declared item.
pub fn Common_Target<'Each>(
	Project:&'Each Project,

	Common:&str,
) -> Result<&'Each Item_Model, String> {
	let Parts:Vec<&str> = Common.split("::").collect();

	if Parts.len() < 3 || Parts[1] != "DTO" {
		return Err(format!(
			"Common target `{Common}` must be `Family::DTO::Path`"
		));
	}

	let Family = Parts[0];

	let Key = Parts[2..].join("::");

	let Model =
		Project.Families.iter().find(|Each| Each.Name == Family).ok_or_else(
			|| format!("Common target family `{Family}` is absent"),
		)?;

	Model.Items.iter().find(|Each| Each.Key == Key).ok_or_else(|| {
		format!("Common target `{Common}` names no declared item")
	})
}

/// The serialized wire field names of one item.
pub fn Wire_Fields(Item:&Item_Model) -> Vec<String> {
	Item.Fields.iter().map(|Each| Each.Wire_Name.clone()).collect()
}

/// The declared Rust field names of one item.
pub fn Rust_Fields(Item:&Item_Model) -> Vec<String> {
	Item.Fields.iter().map(|Each| Each.Rust_Name.clone()).collect()
}

/// The serialized wire variant names of one item.
pub fn Wire_Variants(Item:&Item_Model) -> Vec<String> {
	Item.Variants.iter().map(|Each| Each.Wire_Name.clone()).collect()
}

/// The declared Rust variant names of one item.
pub fn Rust_Variants(Item:&Item_Model) -> Vec<String> {
	Item.Variants.iter().map(|Each| Each.Rust_Name.clone()).collect()
}

/// Parse one mapped Mountain serde item.
///
/// # Errors
///
/// Returns a message when the source is unreadable, unparseable or declares
/// no item with the requested name.
pub fn Mountain_Item(
	LandRoot:&Path,

	Path:&str,

	Struct:&str,
) -> Result<Mountain_Item, String> {
	let At = LandRoot.join(Path);

	let Text = std::fs::read_to_string(&At)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	let Parsed = syn::parse_file(&Text)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	for Item in &Parsed.items {
		match Item {
			syn::Item::Struct(Struct_Item)
				if Struct_Item.ident.to_string() == Struct =>
			{
				let Serde = Parse_Serde(&Struct_Item.attrs);

				let mut Rust_Fields = Vec::new();

				let mut Wire_Fields = Vec::new();

				if let Fields::Named(Named) = &Struct_Item.fields {
					for Field in &Named.named {
						let Some(Ident) = &Field.ident else {
							continue;
						};

						let Field_Serde = Parse_Serde(&Field.attrs);

						if Field_Serde.Skip || Field_Serde.Skip_Serializing {
							continue;
						}

						let Rust_Name = Ident.to_string();

						let Wire_Name =
							Field_Serde.Rename.clone().unwrap_or_else(|| {
								Wire_Field(
									&Rust_Name,
									Serde.Rename_All.as_deref(),
								)
							});

						Rust_Fields.push(Rust_Name);

						Wire_Fields.push(Wire_Name);
					}
				}

				return Ok(Mountain_Item {
					Kind:Item_Kind::Struct,
					Rust_Fields,
					Wire_Fields,
					Rust_Variants:Vec::new(),
					Wire_Variants:Vec::new(),
				});
			},

			syn::Item::Enum(Enum_Item)
				if Enum_Item.ident.to_string() == Struct =>
			{
				let Serde = Parse_Serde(&Enum_Item.attrs);

				let mut Rust_Variants = Vec::new();

				let mut Wire_Variants = Vec::new();

				for Variant in &Enum_Item.variants {
					let Variant_Serde = Parse_Serde(&Variant.attrs);

					if Variant_Serde.Skip || Variant_Serde.Skip_Serializing {
						continue;
					}

					let Rust_Name = Variant.ident.to_string();

					let Wire_Name =
						Variant_Serde.Rename.clone().unwrap_or_else(|| {
							Wire_Variant(
								&Rust_Name,
								Serde.Rename_All.as_deref(),
							)
						});

					Rust_Variants.push(Rust_Name);

					Wire_Variants.push(Wire_Name);
				}

				return Ok(Mountain_Item {
					Kind:Item_Kind::Enum,
					Rust_Fields:Vec::new(),
					Wire_Fields:Vec::new(),
					Rust_Variants,
					Wire_Variants,
				});
			},

			_ => {},
		}
	}

	Err(format!("{}: item `{Struct}` is not declared", At.display()))
}

/// Read every `(Path, Struct)` serde derive site under Mountain's Source tree.
pub fn Mountain_Sites(LandRoot:&Path) -> Vec<(String, String)> {
	let Source_Root = LandRoot.join(Mountain_Source_Root);

	let Derive =
		Regex::new(r"(?s)#\[derive\(([^)]*)\)\]").expect("derive regex");

	let Serde =
		Regex::new(r"\b(?:Serialize|Deserialize)\b").expect("serde regex");

	let Skip = Regex::new(
		r"(?s)\A(?:\s+|//[^\n]*|/\*.*?\*/|#\[(?:[^\[\]]|\[[^\]]*\])*\])*",
	)
	.expect("skip regex");

	let Item =
		Regex::new(r"(?s)\A(?:pub(?:\([^)]*\))?\s+)?(struct|enum)\s+(\w+)")
			.expect("item regex");

	let mut Sites = Vec::new();

	for Entry in WalkDir::new(&Source_Root) {
		let Ok(Entry) = Entry else {
			continue;
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		if Entry.path().extension().and_then(|Each| Each.to_str()) != Some("rs")
		{
			continue;
		}

		let Relative = Entry
			.path()
			.strip_prefix(LandRoot)
			.map(|Each| Each.to_string_lossy().replace('\\', "/"))
			.unwrap_or_default();

		let Ok(Text) = std::fs::read_to_string(Entry.path()) else {
			continue;
		};

		for Captures in Derive.captures_iter(&Text) {
			let Full = Captures.get(0).expect("derive match");

			if !Serde.is_match(&Captures[1]) {
				continue;
			}

			let Rest = &Text[Full.end()..];

			let Skipped = Skip.find(Rest).expect("skip always matches");

			let Tail = &Rest[Skipped.end()..];

			if let Some(Found) = Item.captures(Tail) {
				Sites.push((Relative.clone(), Found[2].to_string()));
			}
		}
	}

	Sites
}

/// The repository root of one source path.
pub fn Root_Of(Path:&Path) -> PathBuf { Path.to_path_buf() }
