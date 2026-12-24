//! # Derive::DTO::Resolve::Resolve_Type: Resolve one raw type to its TypeScript shape.
//!
//! ## Contract
//!
//! - `Fn`: Resolve one raw type to its TypeScript shape.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Resolve`; the parent module owns the shared contract.

/// Resolve one raw type to its TypeScript shape.
pub(crate) fn Fn(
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
			let Shape = Fn(Inner, Family, Module, Imports, All);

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
						Fn(Each, Family, Module, Imports, All)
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
						Fn(Each, Family, Module, Imports, All)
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

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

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

use crate::Derive::DTO::Manifest::Family::Struct as Family;

use crate::Derive::DTO::Model::Ts_Shape::Enum as Ts_Shape;

use crate::Derive::DTO::Raw::Raw_Type::Enum as Raw_Type;

use crate::Derive::DTO::Resolve::Resolve_Item::Fn as Resolve_Item;
