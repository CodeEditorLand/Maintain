//! # Codegen::Generator::DTO::RenderTs: render one family as a TypeScript declaration module
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, Family:&Family_Model) -> Type<String>`: render one
//!   Common DTO family as a TypeScript declaration module through the
//!   TypeScript machine
//!   (`Syntactic::TypeScript::Machine::Entry::Module_At::Fn`), which parses
//!   with OXC, applies the typed `Model::Type_Decl` and `Model::Import_Decl`
//!   rows to the OXC AST, renders with `oxc_codegen` and type-checks through
//!   tsrs at the manifest's Sky path.
//! - `MUST` build every Sky declaration as typed model rows: `Type_Decl` with
//!   typed `Type_Member` fields and `Type` leaves, plus typed `Import_Decl`
//!   rows; the generator never prints TypeScript type, member or import text
//!   (mechanism: `Machine::Module_At`).
//! - Refuses a machine or tsrs refusal as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not write the file; `Fn::Fn` owns the write decision.

/// Render one family as a TypeScript declaration module.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the TypeScript machine refuses the module or
/// its tsrs gate.
pub fn Fn(LandRoot:&Path, Family:&Family_Model) -> Type<String> {
	let mut Sections:Vec<Section> = vec![Section::Text(String::from(
		"// Common DTO declarations generated from \
		 Element/Maintain/Configuration/Source/Derive/DTO/Manifest.\n// Do not \
		 edit by hand; run `Maintain Codegen DTO`.\n",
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
		Sections.push(Section::Type(super::TypeScript::Decl::Fn(Item)));
	}

	Machine::Entry::Module_At::Fn(
		&Module { Sections },
		&LandRoot.join(&Family.Outputs.Sky),
	)
	.map_err(Enum::Manifest)
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use Syntactic::TypeScript::{
	Machine,
	Model::{
		Declare::Import_Decl::Struct as Import_Decl,
		Module::{Section::Enum as Section, Struct as Module},
	},
};

use crate::{
	Derive::DTO::Model::Family_Model::Struct as Family_Model,
	Runtime::Error::{Enum, Result::Type},
};
