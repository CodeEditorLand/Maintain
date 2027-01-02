//! # Contract::Render::TypeScript_Runtime: one public Contract renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::TypeScript_Runtime` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Render the shared compact positional codec runtime module.
pub fn Fn(Output: &Output) -> String {
	let Header = Ts_Header(
		TypeScript_Runtime_Path,
		"generated compact positional codec runtime shared by the \
		 CrossLanguage contract modules.",
		&[
			Generated_Note(),
			String::from(
				"Exports the `PrimitiveTag`, `FieldMode`, `FieldCodec`, \
				 `FieldType` and `FieldRow` types plus strict codec factories \
				 including `Define_Codec` and `Define_Tuple_Codec`; encode and \
				 decode validate field values through \
				 `../../../Function/Boundary.js`.",
			),
			String::from(
				"`Define_Codec` rejects unknown, missing required and \
				 disallowed-null struct fields; `Define_Tuple_Codec` rejects \
				 wrong tuple slot counts.",
			),
		],
		&[String::from(
			"Not re-exported by the compatibility barrel; contract family \
			 modules import the factories from `./CodecRuntime.js`.",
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
				"Compact positional codec runtime shared by the \
				 CrossLanguage contract modules.",
			),
		],
		&Header,
	);

	Out.push_str(TypeScript_Runtime_Body);

	Trim_Trailing_Blank(&mut Out);

	Out
}


use super::Trim_Trailing_Blank::Fn as Trim_Trailing_Blank;
use super::Generated_Note::Fn as Generated_Note;
use super::Ts_Header::Fn as Ts_Header;
use super::Ts_Preamble::Fn as Ts_Preamble;
use super::TypeScript_Runtime_Path::Const as TypeScript_Runtime_Path;
use super::TypeScript_Runtime_Body::Const as TypeScript_Runtime_Body;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
