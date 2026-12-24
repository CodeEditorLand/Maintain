//! # Derive::DTO::Derive::Read::Collect_Imports: Record every cross-family named reference.
//!
//! ## Contract
//!
//! - `Fn`: Record every cross-family named reference.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Derive::Read`; the parent module owns the shared contract.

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

/// Record every cross-family named reference.
pub(crate) fn Fn(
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
		| Ts_Shape::Nullable(Inner) => Fn(Inner, Own, Out),

		Ts_Shape::Tuple(Items) | Ts_Shape::Union(Items) => {
			for Each in Items {
				Fn(Each, Own, Out);
			}
		},

		_ => {},
	}
}
