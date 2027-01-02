//! # Contract::Render::TypeScript_Family: one public Contract renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::TypeScript_Family` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Render one contract family as a TypeScript module: that family's non-shared
/// DTO interfaces/tuples and codecs only.
pub fn Fn(Output: &Output, Family: &str) -> String {
	let Shared = Shared_Names(Output);

	let Types: Vec<&Type_Def> = Output
		.Types
		.iter()
		.filter(|Each| Each.Contract == Family && !Shared.contains(&Each.Name))
		.collect();

	let Body = Render_Ts_Chunks(&Types);

	let mut Refs: BBTreeSet<String> = BBTreeSet::new();

	for Type in &Types {
		for Ref in Type_References(Type) {
			if Shared.contains(&Ref) {
				Refs.insert(Ref);
			}
		}
	}

	let Needs_Codec = Body.contains("Codec<");

	let Needs_JSONValue = Body.contains("JSONValue");

	let Header = Ts_Header(
		&TypeScript_Path_Of(Family),
		&format!(
			"generated DTO types and strict codecs for the `{Family}` \
			 cross-language contract family."
		),
		&[
			Generated_Note(),
			format!(
				"Declares the `{Family}` family's DTO types and their `Codec` \
				 values, built from the compact positional runtime in \
				 `./CodecRuntime.js` and shared types from `./Shared.js`; \
				 `encode` emits wire JSON and `decode` validates and rejects \
				 drift."
			),
		],
		&[String::from(
			"Generated codecs and declarations only: no runtime state, \
			 transport or persistence behavior; cross-family DTO types come \
			 from `./Shared.js`, never duplicated.",
		)],
	);

	let mut Out = Ts_Preamble(
		&[
			format!(
				"Source: {} (sha256 {}).",
				Facts::Schema_Source,
				Output.Source_Digest
			),
			format!("Contracts: {Family}."),
		],
		&Header,
	);

	Out.push_str(&Runtime_Import(&Body));

	if Body.contains("Container<") {
		Out.push_str(Generator::Projection::TS_Container_Import);
	}

	if Needs_Codec || Needs_JSONValue || !Refs.is_empty() {
		Out.push_str(&Shared_Import(&Refs, Needs_Codec, Needs_JSONValue));
	}

	Out.push_str(&Body);

	Trim_Trailing_Blank(&mut Out);

	Out
}


use super::TypeScript_Path_Of::Fn as TypeScript_Path_Of;
use super::Runtime_Import::Fn as Runtime_Import;
use super::Shared_Import::Fn as Shared_Import;
use super::Type_References::Fn as Type_References;
use super::Shared_Names::Fn as Shared_Names;
use super::Generator::Fn as Generator;
use super::Render_Ts_Chunks::Fn as Render_Ts_Chunks;
use super::Trim_Trailing_Blank::Fn as Trim_Trailing_Blank;
use super::Generated_Note::Fn as Generated_Note;
use super::Ts_Header::Fn as Ts_Header;
use super::Ts_Preamble::Fn as Ts_Preamble;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
