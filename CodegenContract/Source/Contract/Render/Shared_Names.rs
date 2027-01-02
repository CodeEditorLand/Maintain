//! # Contract::Render::Shared_Names: one public Contract renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Shared_Names` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// DTO type names emitted in the shared module: types referenced from another
/// contract family, transitively closed over the shared types' own references
/// so `Shared.ts` never imports a family module.
pub fn Fn(Output: &Output) -> BBTreeSet<String> {
	let mut Owners: BBTreeMap<&str, &str> = BBTreeMap::new();

	for Type in &Output.Types {
		Owners.insert(Type.Name.as_str(), Type.Contract.as_str());
	}

	let mut Shared: BBTreeSet<String> = BBTreeSet::new();

	for Type in &Output.Types {
		for Ref in Type_References(Type) {
			if let Some(Owner) = Owners.get(Ref.as_str()) {
				if *Owner != Type.Contract.as_str() {
					Shared.insert(Ref);
				}
			}
		}
	}

	loop {
		let mut Added = false;

		for Type in &Output.Types {
			if !Shared.contains(&Type.Name) {
				continue;
			}

			for Ref in Type_References(Type) {
				if Owners.contains_key(Ref.as_str())
					&& Shared.insert(Ref.clone())
				{
					Added = true;
				}
			}
		}

		if !Added {
			break;
		}
	}

	Shared
}


use super::Type_References::Fn as Type_References;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
