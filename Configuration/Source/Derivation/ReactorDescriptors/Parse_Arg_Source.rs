//! # Derivation::ReactorDescriptors::Parse_Arg_Source: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Parse_Arg_Source` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Render one `ArgSource::ArgumentSource` expression canonically.
pub(super) fn Fn(Expression: &syn::Expr) -> Result<String, String> {
	match Expression {
		syn::Expr::Call(Call) => {
			let Some(Name) = Path_Last_Ident(&Call.func) else {
				return Err(String::from("argument source call has no callee"));
			};

			let Some(First) = Call.args.first() else {
				return Err(format!("argument source `{Name}` has no value"));
			};

			match Name.as_str() {
				"Positional" => {
					let Index = Lit_Usize(First).ok_or_else(|| {
						String::from("Positional needs an integer")
					})?;

					Ok(format!("Positional({Index})"))
				},

				"Named" => {
					let Key = Str_Lit(First).ok_or_else(|| {
						String::from("Named needs a string literal")
					})?;

					Ok(format!("Named({Key:?})"))
				},

				Other => Err(format!("unknown argument source `{Other}`")),
			}
		},

		syn::Expr::Struct(Structure) => {
			let mut Index: Option<usize> = None;

			let mut Key: Option<String> = None;

			for Field in &Structure.fields {
				let syn::Member::Named(Name) = &Field.member else {
					continue;
				};

				match Name.to_string().as_str() {
					"index" => Index = Lit_Usize(&Field.expr),

					"key" => Key = Str_Lit(&Field.expr),

					_ => {},
				}
			}

			let Index = Index.ok_or_else(|| {
				String::from("Field source is missing `index`")
			})?;

			let Key = Key
				.ok_or_else(|| String::from("Field source is missing `key`"))?;

			Ok(format!("Field {{ index:{Index}, key:{Key:?} }}"))
		},

		_ => Err(String::from("unsupported argument source expression")),
	}
}


use super::Str_Lit::Fn as Str_Lit;
use super::Lit_Usize::Fn as Lit_Usize;
use super::Path_Last_Ident::Fn as Path_Last_Ident;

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
