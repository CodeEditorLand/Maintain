//! # Contract::Render::TypeScript_Shared: one public Contract renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::TypeScript_Shared` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Render the shared TypeScript module: the `Codec`/`JSONValue` runtime surface
/// and the DTO types referenced across contract families.
pub fn Fn(Output: &Output) -> String {
	let Shared = Shared_Names(Output);

	let Types: Vec<&Type_Def> = Output
		.Types
		.iter()
		.filter(|Each| Shared.contains(&Each.Name))
		.collect();

	let Body = Render_Ts_Chunks(&Types);

	let Header = Ts_Header(
		TypeScript_Shared_Path,
		"generated shared `Codec` runtime surface and cross-family DTO types.",
		&[
			Generated_Note(),
			String::from(
				"Re-exports `JSONValue` from `../../../Function/Boundary.js` \
				 and declares the `Codec<T>` interface (`encode(Value)` emits \
				 wire JSON, `decode(Wire)` validates and rejects drift).",
			),
			String::from(
				"Carries the DTO types referenced across contract families, \
				 closed over their own references, so family modules import \
				 shared types from `./Shared.js` and this module never imports \
				 a family module.",
			),
		],
		&[String::from(
			"Declarations only: `Codec` has no implementation here; the strict \
			 codec factories live in `CodecRuntime.ts`.",
		)],
	);

	let mut Out = Ts_Preamble(
		&[
			format!(
				"Source: {} (sha256 {}).",
				Facts::Schema_Source,
				Output.Source_Digest
			),
			String::from("Contracts: Shared."),
			String::from(
				"Shared runtime codec surface and the DTO types referenced \
				 across contract families.",
			),
		],
		&Header,
	);

	Out.push_str(&Boundary_Type_Import());

	if Body.contains("Container<") {
		Out.push_str(Generator::Projection::TS_Container_Import);
	}

	Out.push_str(&Runtime_Import(&Body));

	Out.push_str("export type { JSONValue };\n\n");

	Out.push_str(
		"/** Runtime codec: encode validates and emits canonical wire JSON; \
		 decode validates and rejects drift. */\n",
	);

	Out.push_str(
		"export interface Codec<T> {\n\tencode(Value: T): JSONValue;\n\t\
		 decode(Wire: unknown): T;\n}\n\n",
	);

	Out.push_str(&Body);

	Trim_Trailing_Blank(&mut Out);

	Out
}


use super::Runtime_Import::Fn as Runtime_Import;
use super::Boundary_Type_Import::Fn as Boundary_Type_Import;
use super::Shared_Names::Fn as Shared_Names;
use super::Generator::Fn as Generator;
use super::Render_Ts_Chunks::Fn as Render_Ts_Chunks;
use super::Trim_Trailing_Blank::Fn as Trim_Trailing_Blank;
use super::Generated_Note::Fn as Generated_Note;
use super::Ts_Header::Fn as Ts_Header;
use super::Ts_Preamble::Fn as Ts_Preamble;
use super::TypeScript_Shared_Path::Const as TypeScript_Shared_Path;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
