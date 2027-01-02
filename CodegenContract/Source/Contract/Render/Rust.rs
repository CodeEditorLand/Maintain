//! # Contract::Render::Rust: one public Contract renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::Rust` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Render the Rust DTO module.
pub fn Fn(Output: &Output) -> String {
	let mut Out = String::new();

	Line(
		&mut Out,
		&format!(
			"//! # Generated::Contract::CrossLanguage: generated cross-language DTOs ({})",
			Contract_Names(&Output.Types).join(", ")
		),
	);

	Line(&mut Out, "//!");

	Line(&mut Out, "//! ## Contract");

	Line(&mut Out, "//!");

	Line(
		&mut Out,
		&format!(
			"//! - Generated from `{}` (sha256 `{}`) by",
			Facts::Schema_Source,
			Output.Source_Digest
		),
	);

	Line(
		&mut Out,
		&format!(
			"//!   `{}` (`{}`, `{}`);",
			::CodegenDTOModel::Model::Producer,
			::CodegenDTOModel::Model::Domain_ID,
			::CodegenDTOModel::Model::Domain_Version
		),
	);

	Line(
		&mut Out,
		&format!(
			"//!   `MUST NOT` be edited by hand. Regen: `{}`.",
			::CodegenDTOModel::Model::Regen
		),
	);

	Line(
		&mut Out,
		"//! - Wire field names are camelCase; Rust fields are snake_case with serde `rename_all = \"camelCase\"`,",
	);

	Line(
		&mut Out,
		"//!   explicit `rename` when an acronym suffix does not round-trip (for example `parentSessionID`),",
	);

	Line(
		&mut Out,
		"//!   `skip_serializing_if = \"Option::is_none\"` for optional fields and `alias` for historical spellings.",
	);

	Line(
		&mut Out,
		"//! - Optional nullable fields normalize `null` to absent on both sides; non-optional nullable fields",
	);

	Line(&mut Out, "//!   serialize `None` as `null`.");

	Line(&mut Out, "//!");

	Line(&mut Out, "//! ## Limits");

	Line(&mut Out, "//!");

	Line(
		&mut Out,
		"//! - `json` slots are opaque `serde_json::Value`; the shared URI codec owns their inner shape.",
	);

	Line(
		&mut Out,
		"//! - Wired as `Common::Generated::Contract::CrossLanguage`; Mountain/Vine producers construct",
	);

	Line(
		&mut Out,
		"//!   these structs directly, so any field rename is checked by the Rust compiler.",
	);

	Line(&mut Out, "");

	Line(&mut Out, &Generator().Banner(false));

	Line(&mut Out, "");

	let Types: Vec<&Type_Def> = Output.Types.iter().collect();

	let Chunks: Vec<String> =
		::Runtime::Pool::Ordered::Fn::Fn(&Types, |Type| {
			Ok::<String, ::Generator::Runtime::Error::RuntimeErrorEnum>(
				Render_Rust_Chunk(Type),
			)
		})
		.unwrap_or_else(|_| {
			Types.iter().map(|Type| Render_Rust_Chunk(Type)).collect()
		});

	for Chunk in Chunks {
		Out.push_str(&Chunk);
	}

	Line(&mut Out, "");

	Line(&mut Out, "use serde::{Deserialize, Serialize};");

	Line(&mut Out, "use serde_json::Value;");

	Out
}


use super::Line::Fn as Line;
use super::Contract_Names::Fn as Contract_Names;
use super::Generator::Fn as Generator;
use super::Render_Rust_Chunk::Fn as Render_Rust_Chunk;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
