//! # Codegen::DTO: the generated Sky DTO declarations and Mountain aliases
//!
//! ## Contract
//!
//! - `Render_Ts(<LandRoot>, <Family>) -> Type<String>`: render one Common DTO
//!   family as a TypeScript declaration module through the TypeScript machine
//!   (`Syntactic::TypeScript::Machine::Module_At`), which parses with OXC,
//!   renders with `oxc_codegen` and type-checks through tsrs at the manifest's
//!   Sky path.
//! - `Render_Rust(<Project>, <Family>) -> Type<String>`: render the Mountain
//!   DTO aliases of one family (`pub type` rows inside a module tree mirroring
//!   the Mountain source paths) from `quote!` tokens through
//!   `Store::Emit::Render`.
//! - `Fn(<LandRoot>, <DryRun>) -> Type<bool>`: derive the Common DTO project
//!   through `Derive::DTO::Fn`, render every family's Sky and Mountain output,
//!   and write each only when its bytes differ and `DryRun` is false; return
//!   whether any output changed.
//! - `MUST` read the DTO facts from `Derive::DTO`, never from a second DTO list
//!   (mechanism: one `Project`).
//! - `MUST` keep the Sky declaration in the TypeScript model; every interface
//!   member and type alias is built from typed `Patch` rows (mechanism:
//!   `Machine::Module_At`).
//! - `MUST NOT` write in a dry run (mechanism: `if !DryRun`).
//! - Refuses a derivation, render, parse or write failure as `Enum::Manifest` /
//!   `Enum::IO`.
//!
//! ## Limits
//!
//! - The Mountain aliases are declaration rows, not a runtime adapter: a `Mode:
//!   "Adapt"` row still aliases the Common target and the call site owns the
//!   adaptation.
//! - Does not wire the generated Mountain tree into `Mountain`'s module list;
//!   it is a generated alias ledger consumed by the migration.
//! - A serde-tagged data enum is declared as the union of its payload types;
//!   the discriminant key stays with the Rust serde attribute.
//!
//! Because: the family manifest names the DTOs and the Rust source owns their
//! fields, so one derivation feeds the Sky declarations, the Mountain aliases
//! and the parity gate.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;
use Syntactic::TypeScript::{
	Machine,
	Model::{Kind, Module, Patch, Section, Value},
};

use crate::{
	Derive::DTO::{Family_Model, Item_Kind, Item_Model, Project, Ts_Shape},
	Runtime::Error::{Enum, Result::Type},
};

/// The provenance producer stamped on the generated DTO files.
const Producer:&str = "Maintain Codegen DTO";

/// Render the TypeScript shape of one resolved type.
fn Ts_Type(Shape:&Ts_Shape) -> String {
	match Shape {
		Ts_Shape::String => String::from("string"),

		Ts_Shape::Number => String::from("number"),

		Ts_Shape::Bool => String::from("boolean"),

		Ts_Shape::Unknown => String::from("unknown"),

		Ts_Shape::Null => String::from("null"),

		Ts_Shape::Array(Inner) => {
			let Text = Ts_Type(Inner);

			if Text.contains(" | ") {
				format!("({Text})[]")
			} else {
				format!("{Text}[]")
			}
		},

		Ts_Shape::Tuple(Items) => {
			let Parts:Vec<String> = Items.iter().map(Ts_Type).collect();

			format!("[{}]", Parts.join(", "))
		},

		Ts_Shape::Record(Inner) => {
			format!("Record<string, {}>", Ts_Type(Inner))
		},

		Ts_Shape::Named { Name, .. } => Name.clone(),

		Ts_Shape::Union(Items) => {
			let Parts:Vec<String> = Items.iter().map(Ts_Type).collect();

			Parts.join(" | ")
		},

		Ts_Shape::Nullable(Inner) => {
			format!("{} | null", Ts_Type(Inner))
		},
	}
}

/// The interface member text of one field.
fn Member(Field:&crate::Derive::DTO::Field_Model) -> String {
	let Question = match Field.Optional {
		true => "?",

		false => "",
	};

	let mut Type_Text = Ts_Type(&Field.Type);

	if Field.Nullable {
		Type_Text.push_str(" | null");
	}

	format!("{}{Question}: {Type_Text};", Field.Wire_Name)
}

/// The TypeScript declaration rows of one item.
fn Ts_Patch(Item:&Item_Model) -> Patch {
	match Item.Kind {
		Item_Kind::Struct => {
			match &Item.Inner {
				Some(Inner) => {
					Patch {
						Name:Item.Name.clone(),

						Value:Value::Null,

						Kind:Kind::TypeAlias,

						Export:true,

						Doc:None,

						Type:Some(Ts_Type(Inner)),

						Members:Vec::new(),
					}
				},

				None => {
					Patch {
						Name:Item.Name.clone(),

						Value:Value::Null,

						Kind:Kind::Interface,

						Export:true,

						Doc:None,

						Type:None,

						Members:Item.Fields.iter().map(Member).collect(),
					}
				},
			}
		},

		Item_Kind::Enum => {
			let Data = Item.Variants.iter().any(|Each| Each.Payload.is_some());

			if Data && Item.Tagged {
				let Parts:Vec<String> = Item
					.Variants
					.iter()
					.map(|Each| {
						match &Each.Payload {
							Some(Payload) => Ts_Type(Payload),

							None => {
								format!("\"{}\"", Each.Wire_Name)
							},
						}
					})
					.collect();

				Patch {
					Name:Item.Name.clone(),

					Value:Value::Null,

					Kind:Kind::TypeAlias,

					Export:true,

					Doc:None,

					Type:Some(Parts.join(" | ")),

					Members:Vec::new(),
				}
			} else {
				let Members:Vec<Value> = Item
					.Variants
					.iter()
					.map(|Each| Value::String(Each.Wire_Name.clone()))
					.collect();

				Patch {
					Name:Item.Name.clone(),

					Value:Value::Union(Members),

					Kind:Kind::TypeAlias,

					Export:true,

					Doc:None,

					Type:None,

					Members:Vec::new(),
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
	let mut Header = String::from(
		"// Common DTO declarations generated from \
		 Element/Common/Configuration/DTO.json.\n// Do not edit by hand; run \
		 `Maintain Codegen DTO`.\n",
	);

	let mut Imports:BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

	for (Other, Name) in &Family.Imports {
		Imports.entry(Other.clone()).or_default().insert(Name.clone());
	}

	if !Imports.is_empty() {
		for (Other, Names) in &Imports {
			let Joined = Names.iter().cloned().collect::<Vec<_>>().join(", ");

			Header.push_str(&format!(
				"import type {{ {Joined} }} from \"./{Other}\";\n"
			));
		}
	}

	let mut Sections:Vec<Section> = vec![Section::Text(Header)];

	for Item in &Family.Items {
		Sections.push(Section::Declaration(Ts_Patch(Item)));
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

		let Target =
			format!("Common::{}::DTO::{}", Parts[0], Parts[2..].join("::"));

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

	let Rendered = Store::Emit::Render(Tokens)
		.map_err(|Each| Enum::Manifest(format!("dto: {Each}")))?;

	let Header = format!(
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
		 //! - The module tree mirrors the Mountain source paths and is not \
		 wired into the crate root.\n\
		 //!\n\
		 //! Because: the alias ledger is a projection of the classification \
		 manifest over the Common DTO families.\n\n",
		Name = Family.Name
	);

	Ok(format!("{Header}{Rendered}"))
}

/// Emit the generated Sky DTO declarations and Mountain DTO aliases.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the DTO project cannot be derived or
/// rendered, and `Enum::IO` when a target cannot be read or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Project = crate::Derive::DTO::Fn(LandRoot)
		.map_err(|Each| Enum::Manifest(format!("dto: {Each}")))?;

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
