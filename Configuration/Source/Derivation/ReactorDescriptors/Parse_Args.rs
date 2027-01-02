//! # Derivation::ReactorDescriptors::Parse_Args: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Parse_Args` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Parse one `args: &[ArgSpec::ArgumentSpec { ... }, ...]` list.
pub(super) fn Fn(Expression: &syn::Expr) -> Result<Vec<Source_Argument>, String> {
	let Array = Array_Of(Expression)?;

	let mut Out: Vec<Source_Argument> = Vec::new();

	for Each in &Array.elems {
		let syn::Expr::Struct(Structure) = Each else {
			return Err(String::from("argument is not a struct literal"));
		};

		let mut Name: Option<String> = None;

		let mut Source: Option<String> = None;

		let mut Kind: Option<String> = None;

		let mut Required: Option<bool> = None;

		for Field in &Structure.fields {
			let syn::Member::Named(Key) = &Field.member else {
				continue;
			};

			match Key.to_string().as_str() {
				"name" => Name = Str_Lit(&Field.expr),

				"source" => Source = Some(Parse_Arg_Source(&Field.expr)?),

				"kind" => Kind = Path_Last_Ident(&Field.expr),

				"required" => Required = Bool_Lit(&Field.expr),

				_ => {},
			}
		}

		Out.push(Source_Argument {
			Name: Name
				.ok_or_else(|| String::from("argument is missing `name`"))?,

			Source: Source
				.ok_or_else(|| String::from("argument is missing `source`"))?,

			Kind: Kind
				.ok_or_else(|| String::from("argument is missing `kind`"))?,

			Required: Required.ok_or_else(|| {
				String::from("argument is missing `required`")
			})?,
		});
	}

	Ok(Out)
}


use super::Parse_Arg_Source::Fn as Parse_Arg_Source;
use super::Array_Of::Fn as Array_Of;
use super::Str_Lit::Fn as Str_Lit;
use super::Bool_Lit::Fn as Bool_Lit;
use super::Path_Last_Ident::Fn as Path_Last_Ident;
use super::Source_Argument::Struct as Source_Argument;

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
