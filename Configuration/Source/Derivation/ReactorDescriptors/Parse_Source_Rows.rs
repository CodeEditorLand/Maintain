//! # Derivation::ReactorDescriptors::Parse_Source_Rows: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Parse_Source_Rows` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Parse the compact `pub const ROWS: &[Row::Struct] = &[...]` table.
pub(super) fn Fn(
	Source: &str,

	Label: &str,
) -> Result<Vec<Source_Row>, String> {
	let File =
		syn::parse_file(Source).map_err(|Why| format!("{Label}: {Why}"))?;

	for Item in &File.items {
		let Array = Array_Of(match Item {
			syn::Item::Const(Constant) if Constant.ident == "ROWS" => {
				&Constant.expr
			},

			syn::Item::Static(Value) if Value.ident == "ROWS" => &Value.expr,

			_ => continue,
		})
		.map_err(|Why| format!("{Label}: ROWS: {Why}"))?;

		let mut Rows: Vec<Source_Row> = Vec::new();

		for (Index, Each) in Array.elems.iter().enumerate() {
			let syn::Expr::Struct(Structure) = Each else {
				return Err(format!(
					"{Label}: ROWS[{Index}] is not a struct literal"
				));
			};

			let mut Channel: Option<String> = None;

			let mut Args: Option<Vec<Source_Argument>> = None;

			let mut Result_Layout: Option<String> = None;

			let mut Target: Option<String> = None;

			let mut Capability: Option<String> = None;

			let mut Context: Option<String> = None;

			let mut Contract: Option<String> = None;

			for Field in &Structure.fields {
				let syn::Member::Named(Key) = &Field.member else {
					continue;
				};

				match Key.to_string().as_str() {
					"channel" => Channel = Path_Last_Ident(&Field.expr),

					"args" => {
						Args =
							Some(Parse_Args(&Field.expr).map_err(|Why| {
								format!("{Label}: ROWS[{Index}].args: {Why}")
							})?);
					},

					"result_layout" => Result_Layout = Str_Lit(&Field.expr),

					"target" => Target = Str_Lit(&Field.expr),

					"capability" => Capability = Str_Lit(&Field.expr),

					"context" => Context = Path_Last_Ident(&Field.expr),

					"contract" => Contract = Call_Last_Ident(&Field.expr),

					_ => {},
				}
			}

			let Missing = |Field: &str| {
				format!("{Label}: ROWS[{Index}] is missing `{Field}`")
			};

			Rows.push(Source_Row {
				Channel: Channel.ok_or_else(|| Missing("channel"))?,

				Args: Args.ok_or_else(|| Missing("args"))?,

				Result_Layout: Result_Layout
					.ok_or_else(|| Missing("result_layout"))?,

				Target: Target.ok_or_else(|| Missing("target"))?,

				Capability: Capability.ok_or_else(|| Missing("capability"))?,

				Context,

				Contract,
			});
		}

		return Ok(Rows);
	}

	Err(format!("{Label}: ROWS table not found"))
}


use super::Parse_Args::Fn as Parse_Args;
use super::Array_Of::Fn as Array_Of;
use super::Str_Lit::Fn as Str_Lit;
use super::Path_Last_Ident::Fn as Path_Last_Ident;
use super::Call_Last_Ident::Fn as Call_Last_Ident;
use super::Source_Argument::Struct as Source_Argument;
use super::Source_Row::Struct as Source_Row;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Hosted::Derivation::{
	Certificate,
	Context,
	Domain as Derivation_Domain,
	Error,
	Fingerprint,
	Severity,
};
