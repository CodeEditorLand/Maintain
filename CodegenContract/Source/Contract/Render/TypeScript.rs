//! # Contract::Render::TypeScript: one public Contract renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Contract::Render::TypeScript` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Render the compatibility barrel re-exporting the shared module and every
/// contract-family module in schema contract order.
pub fn Fn(Output: &Output) -> String {
	let Families = Contract_Names(&Output.Types);

	let Header = Ts_Header(
		TypeScript_Path,
		"generated compatibility barrel re-exporting the shared codec surface \
		 and every contract family module.",
		&[
			Generated_Note(),
			format!(
				"Re-exports `./CrossLanguage/Shared.js` and the {} contract \
				 family modules in schema contract order, so existing \
				 `CrossLanguage` imports keep one path.",
				Families.len()
			),
		],
		&[String::from(
			"Declares no types or codecs of its own; it does not re-export the \
			 compact codec runtime module, which family modules import directly.",
		)],
	);

	let mut Out = Ts_Preamble(
		&[
			format!(
				"Source: {} (sha256 {}).",
				Facts::Schema_Source,
				Output.Source_Digest
			),
			format!("Contracts: {}.", Families.join(", ")),
			String::from(
				"Split layout: Shared.ts holds the runtime codec surface and \
				 cross-family DTO types; CodecRuntime.ts holds the compact \
				 positional codec runtime; one module per contract family; this \
				 compatibility barrel re-exports Shared and every family module.",
			),
		],
		&Header,
	);

	Out.push_str("export * from \"./CrossLanguage/Shared.js\";\n\n");

	for Family in &Families {
		let _ =
			write!(Out, "export * from \"./CrossLanguage/{Family}.js\";\n\n");
	}

	Trim_Trailing_Blank(&mut Out);

	Out
}


use super::Contract_Names::Fn as Contract_Names;
use super::Trim_Trailing_Blank::Fn as Trim_Trailing_Blank;
use super::Generated_Note::Fn as Generated_Note;
use super::Ts_Header::Fn as Ts_Header;
use super::Ts_Preamble::Fn as Ts_Preamble;
use super::TypeScript_Path::Const as TypeScript_Path;

use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
