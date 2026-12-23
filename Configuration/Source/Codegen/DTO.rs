//! # Codegen::DTO: the generated Sky DTO declarations and Mountain aliases
//!
//! ## Contract
//!
//! - `Render_Ts(<LandRoot>, <Family>) -> Type<String>`: render one Common DTO
//!   family as a TypeScript declaration module through the TypeScript machine
//!   (`Syntactic::TypeScript::Machine::Module_At`), which parses with OXC,
//!   applies the typed `Model::Type_Decl` and `Model::Import_Decl` rows to the
//!   OXC AST, renders with `oxc_codegen` and type-checks through tsrs at the
//!   manifest's Sky path.
//! - `Render_Rust(<Project>, <Family>) -> Type<String>`: render the Mountain
//!   DTO aliases of one family (`pub type` rows inside a module tree mirroring
//!   the Mountain source paths) from `quote!` tokens through
//!   `Store::Emit::Render`.
//! - `Fn(<LandRoot>, <DryRun>) -> Type<bool>`: derive the Common DTO project
//!   through `Derive::DTO::Fn`, render every family's Sky and Mountain output,
//!   and write each only when its bytes differ and `DryRun` is false; return
//!   whether any output changed.
//! - `MUST` read the DTO facts from `Derive::DTO`, never from a second DTO
//!   list (mechanism: one `Project`).
//! - `MUST` build every Sky declaration as typed model rows: `Type_Decl` with
//!   typed `Type_Member` fields and `Type` leaves, plus typed `Import_Decl`
//!   rows; the generator never prints TypeScript type, member or import text
//!   (mechanism: `Machine::Module_At`).
//! - `MUST NOT` write in a dry run (mechanism: `if !DryRun`).
//! - Refuses a derivation, render, parse or write failure as `Enum::Manifest` /
//!   `Enum::IO`.
//!
//! ## Limits
//!
//! - The Mountain aliases are declaration rows, not a runtime adapter: a
//!   `Mode: "Adapt"` row still aliases the Common target and the call site
//!   owns the adaptation.
//! - The generated Mountain alias tree is compiled from `Mountain`'s
//!   `Generated_DTO` module tree; the aliases are still a declaration ledger
//!   consumed by the migration, not a runtime adapter.
//! - A serde-tagged data enum is declared as the union of its payload types;
//!   the discriminant key stays with the Rust serde attribute.
//!
//! Because: the family manifest names the DTOs and the Rust source owns their
//! fields, so one derivation feeds the Sky declarations, the Mountain aliases
//! and the parity gate.

use std::{
	collections::{BTreeMap, BTreeSet},
	fmt::Write as _,
	path::Path,
};

use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;
use Syntactic::TypeScript::{
	Machine,
	Model::{
		Import_Decl,
		Module,
		Section,
		Type as Type_Model,
		Type_Decl,
		Type_Member,
	},
};

use crate::{
	Derive::DTO::{Family_Model, Item_Kind, Item_Model, Project, Ts_Shape},
	Runtime::Error::{Enum, Result::Type},
};

/// The provenance producer stamped on the generated DTO files.
const Producer:&str = "Maintain Codegen DTO";

/// Map one resolved DTO shape to the typed TypeScript model.
fn Ts_Type(Shape:&Ts_Shape) -> Type_Model {
	match Shape {
		Ts_Shape::String => Type_Model::Named(String::from("string")),

		Ts_Shape::Number => Type_Model::Named(String::from("number")),

		Ts_Shape::Bool => Type_Model::Named(String::from("boolean")),

		Ts_Shape::Unknown => Type_Model::Named(String::from("unknown")),

		Ts_Shape::Null => Type_Model::Named(String::from("null")),

		Ts_Shape::Array(Inner) => {
			Type_Model::Array(Box::new(Ts_Type(Inner)))
		},

		Ts_Shape::Tuple(Items) => {
			Type_Model::Tuple(Items.iter().map(Ts_Type).collect())
		},

		Ts_Shape::Record(Inner) => Type_Model::Generic(
			String::from("Record"),
			vec![
				Type_Model::Named(String::from("string")),
				Ts_Type(Inner),
			],
		),

		Ts_Shape::Named { Name, .. } => Type_Model::Named(Name.clone()),

		Ts_Shape::Union(Items) => {
			Type_Model::Union(Items.iter().map(Ts_Type).collect())
		},

		Ts_Shape::Nullable(Inner) => Type_Model::Union(vec![
			Ts_Type(Inner),
			Type_Model::Named(String::from("null")),
		]),
	}
}

/// Map one serialized field to a typed interface member.
fn Member(Field:&crate::Derive::DTO::Field_Model) -> Type_Member {
	let Shape = match Field.Nullable {
		true => Type_Model::Union(vec![
			Ts_Type(&Field.Type),
			Type_Model::Named(String::from("null")),
		]),

		false => Ts_Type(&Field.Type),
	};

	Type_Member {
		Name:Field.Wire_Name.clone(),
		Type:Shape,
		Optional:Field.Optional,
	}
}

/// Map one derived DTO item to a typed declaration row.
fn Ts_Decl(Item:&Item_Model) -> Type_Decl {
	match Item.Kind {
		Item_Kind::Struct => match &Item.Inner {
			Some(Inner) => Type_Decl {
				Name:Item.Name.clone(),
				Export:true,
				Members:Vec::new(),
				Alias:Some(Ts_Type(Inner)),
			},

			None => Type_Decl {
				Name:Item.Name.clone(),
				Export:true,
				Members:Item.Fields.iter().map(Member).collect(),
				Alias:None,
			},
		},

		Item_Kind::Enum => {
			let Data = Item.Variants.iter().any(|Each| Each.Payload.is_some());

			if Data && Item.Tagged {
				let Items:Vec<Type_Model> = Item
					.Variants
					.iter()
					.map(|Each| match &Each.Payload {
						Some(Payload) => Ts_Type(Payload),

						None => {
							Type_Model::Literal(Each.Wire_Name.clone())
						},
					})
					.collect();

				Type_Decl {
					Name:Item.Name.clone(),
					Export:true,
					Members:Vec::new(),
					Alias:Some(Type_Model::Union(Items)),
				}
			} else {
				let Items:Vec<Type_Model> = Item
					.Variants
					.iter()
					.map(|Each| {
						Type_Model::Literal(Each.Wire_Name.clone())
					})
					.collect();

				Type_Decl {
					Name:Item.Name.clone(),
					Export:true,
					Members:Vec::new(),
					Alias:Some(Type_Model::Union(Items)),
				}
			}
		},
	}
}

/// Render one family as a TypeScript declaration module.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the TypeScript machine refuses the module or
/// its tsrs gate.
pub fn Render_Ts(LandRoot:&Path, Family:&Family_Model) -> Type<String> {
	let mut Sections:Vec<Section> = vec![Section::Text(String::from(
		"// Common DTO declarations generated from \
		 Element/Common/Configuration/DTO.json.\n// Do not edit by hand; run \
		 `Maintain Codegen DTO`.\n",
	))];

	let mut Imports:BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

	for (Other, Name) in &Family.Imports {
		Imports.entry(Other.clone()).or_default().insert(Name.clone());
	}

	for (Other, Names) in Imports {
		Sections.push(Section::Import(Import_Decl {
			Names:Names.into_iter().collect(),
			From:Other,
			Type_Only:true,
		}));
	}

	for Item in &Family.Items {
		Sections.push(Section::Type(Ts_Decl(Item)));
	}

	let At = LandRoot.join(&Family.Outputs.Sky);

	Machine::Module_At(&Module { Sections }, &At).map_err(Enum::Manifest)
}

/// One node of the Mountain alias module tree.
#[derive(Default)]
struct Alias_Node {
	/// `(alias name, Common path)` rows in this module.
	Aliases:BTreeMap<String, String>,

	/// Child modules by name.
	Children:BTreeMap<String, Alias_Node>,
}

/// Insert one alias at its module path.
fn Alias_Insert(Node:&mut Alias_Node, Path:&[String], Name:&str, Target:&str) {
	if let Some((First, Rest)) = Path.split_first() {
		Alias_Insert(
			Node.Children.entry(First.clone()).or_default(),
			Rest,
			Name,
			Target,
		);
	} else {
		Node.Aliases.insert(Name.to_string(), Target.to_string());
	}
}

/// Render one alias node and its children as Rust tokens.
fn Alias_Tokens(Node:&Alias_Node) -> TokenStream {
	let mut Out = TokenStream::new();

	for (Name, Target) in &Node.Aliases {
		let Ident = Ident::new(Name, Span::call_site());

		let Target_Path:syn::Path =
			syn::parse_str(Target).unwrap_or_else(|_| {
				syn::parse_str::<syn::Path>("Common::Unknown")
					.expect("static path")
			});

		Out.extend(quote! { pub type #Ident = #Target_Path; });
	}

	for (Name, Child) in &Node.Children {
		let Ident = Ident::new(Name, Span::call_site());

		let Body = Alias_Tokens(Child);

		Out.extend(quote! { pub mod #Ident { #Body } });
	}

	Out
}

/// Render the Mountain alias module of one family.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the Common target path or the quoted tokens
/// do not parse.
pub fn Render_Rust(Project:&Project, Family:&Family_Model) -> Type<String> {
	let mut Root = Alias_Node::default();

	let mut Count = 0usize;

	for Row in &Project.Classification.Mapped {
		let Parts:Vec<&str> = Row.Common.split("::").collect();

		if Parts.len() < 3 || Parts[1] != "DTO" || Parts[0] != Family.Name {
			continue;
		}

		let mut Target = String::from("Common::");

		let _ = write!(
			Target,
			"{}::DTO::{}",
			Parts[0],
			Parts[2..].join("::")
		);

		let Path = Row
			.Path
			.strip_prefix("Element/Mountain/Configuration/Source/")
			.unwrap_or(Row.Path.as_str())
			.strip_suffix(".rs")
			.unwrap_or(Row.Path.as_str());

		let Segments:Vec<String> = Path.split('/').map(String::from).collect();

		if Segments.is_empty() {
			continue;
		}

		Alias_Insert(&mut Root, &Segments, &Row.Struct, &Target);

		Count += 1;
	}

	let Const = quote! {
		/// The number of Mountain DTO aliases in this generated family.
		pub const MAPPED_COUNT: usize = #Count;
	};

	let Body = Alias_Tokens(&Root);

	let Tokens = quote! { #Const #Body };

	let Rendered = Store::Emit::Render(Tokens).map_err(|Each| {
		let mut Message = String::from("dto: ");

		let _ = write!(Message, "{Each}");

		Enum::Manifest(Message)
	})?;

	let mut Header = String::new();

	let _ = write!(
		Header,
		"//! # Generated::DTO::{Name}: Mountain DTO aliases over \
		 `Common::{Name}::DTO`\n\
		 //!\n\
		 //! ## Contract\n\
		 //!\n\
		 //! - Each `pub type` aliases one Mapped Mountain DTO to its Common \
		 target (`Classification.Mapped`).\n\
		 //! - `MAPPED_COUNT` is the number of aliases in this family.\n\
		 //! - `MUST NOT` be edited by hand: `Maintain Codegen DTO` writes this \
		 file.\n\
		 //!\n\
		 //! ## Limits\n\
		 //!\n\
		 //! - A `Mode: \"Adapt\"` row aliases the Common target; the call site \
		 owns the adaptation.\n\
		 //! - The module tree mirrors the Mountain source paths and is included \
		 from `Generated_DTO`.\n\
		 //!\n\
		 //! Because: the alias ledger is a projection of the classification \
		 manifest over the Common DTO families.\n\n",
		Name = Family.Name
	);

	let _ = write!(Header, "{Rendered}");

	Ok(Header)
}

/// Emit the generated Sky DTO declarations and Mountain DTO aliases.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the DTO project cannot be derived or
/// rendered, and `Enum::IO` when a target cannot be read or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Project = crate::Derive::DTO::Fn(LandRoot).map_err(|Each| {
		let mut Message = String::from("dto: ");

		let _ = write!(Message, "{Each}");

		Enum::Manifest(Message)
	})?;

	let mut Changed = false;

	// Families with no cross-family imports render first, so an imported
	// family's declaration file exists before a dependent family is
	// type-checked.
	let mut Order:Vec<&Family_Model> = Project.Families.iter().collect();

	Order.sort_by_key(|Each| !Each.Imports.is_empty());

	for Family in Order {
		let Ts = Render_Ts(LandRoot, Family)?;

		let Ts_Path = LandRoot.join(&Family.Outputs.Sky);

		let Ts_Changed =
			super::Table::Differs(&Ts_Path, Ts.as_bytes(), Producer)?;

		let Rust = Render_Rust(&Project, Family)?;

		let Rust_Path = LandRoot.join(&Family.Outputs.Mountain);

		let Rust_Changed =
			super::Table::Differs(&Rust_Path, Rust.as_bytes(), Producer)?;

		if !DryRun {
			if Ts_Changed {
				super::Table::Write(&Ts_Path, &Ts, Producer)?;
			}

			if Rust_Changed {
				super::Table::Write(&Rust_Path, &Rust, Producer)?;
			}
		}

		Changed |= Ts_Changed || Rust_Changed;
	}

	Ok(Changed)
}
*** End Patch
