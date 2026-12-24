//! # Build::Transaction::Mountain::Fact::EffectClaims::Fn: Render the generated module from the fact file.
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Result<String, String>`: render
//!   `Configuration/Generated/Rest/EffectClaims.rs` from the `effectClaims` fact
//!   as `quote!` tokens printed through `Hosted::Code::Pretty`.
//! - `MUST` emit every fact row in fact order as `(domain, method, kind)`,
//!   group the exact methods and the `(method, kind)` rows per domain in sorted
//!   `BTreeMap` order, and keep the `Matches`, `Claimed` and `Domain` lookups.
//! - `MUST NOT` splice the Rust text by hand: every item is a token tree built
//!   with `quote!` and formatted by `prettyplease`.
//!
//! ## Limits
//!
//! - Does not write the file; `EmitEffectClaims` owns the path and write.
//! - The leading file comments are passed as the header string, not as tokens.

/// Render the generated module from the fact file.
///
/// # Errors
///
/// Returns a message naming the file when it cannot be read or parsed.
pub fn Fn(At:&Path) -> Result<String, String> {
	let Text = std::fs::read_to_string(At).map_err(|Each| {
		let mut Message = String::new();

		let _ = write!(Message, "{}: {Each}", At.display());

		Message
	})?;

	let Parsed:Vec<Rest::Fact::Upstream::EffectClaims::Contract::Row::Struct> =
		serde_json::from_str(&Text).map_err(|Each| {
			let mut Message = String::new();

			let _ = write!(Message, "{}: {Each}", At.display());

			Message
		})?;

	let mut Exact:BTreeMap<&str, Vec<&str>> = BTreeMap::new();

	let mut Kinds:BTreeMap<&str, Vec<(&str, &str)>> = BTreeMap::new();

	for Each in &Parsed {
		if Each.Kind == "Exact" {
			Exact
				.entry(Each.Domain.as_str())
				.or_default()
				.push(Each.Method.as_str());
		}

		Kinds
			.entry(Each.Domain.as_str())
			.or_default()
			.push((Each.Method.as_str(), Each.Kind.as_str()));
	}

	let RowTokens:Vec<TokenStream> = Parsed
		.iter()
		.map(|Each| {
			let Domain = Each.Domain.as_str();

			let Method = Each.Method.as_str();

			let Kind = Each.Kind.as_str();

			quote! { (#Domain, #Method, #Kind) }
		})
		.collect();

	let ExactArms:Vec<TokenStream> = Exact
		.iter()
		.map(|(Domain, Methods)| {
			let Domain = *Domain;

			let Methods:Vec<&str> = Methods.to_vec();

			quote! { #Domain => &[#(#Methods),*], }
		})
		.collect();

	let KindArms:Vec<TokenStream> = Kinds
		.iter()
		.map(|(Domain, Rows)| {
			let Domain = *Domain;

			let Rows:Vec<TokenStream> = Rows
				.iter()
				.map(|Pair| {
					let (Method, Kind) = *Pair;

					quote! { (#Method, #Kind) }
				})
				.collect();

			quote! { #Domain => &[#(#Rows),*], }
		})
		.collect();

	let Tokens = quote! {
		/// Every claim row: `(domain, method, kind)` with `kind` one of
		/// `Exact`, `Prefix`, `Suffix` or `Gate`.
		pub const Rows: &[(&str, &str, &str)] = &[#(#RowTokens),*];

		/// The exact methods `Domain` claims.
		pub fn Claims(Domain: &str) -> &'static [&'static str] {
			match Domain {
				#(#ExactArms)*
				_ => &[],
			}
		}

		/// The `(method, kind)` claims `Domain` makes.
		pub fn Kinds(Domain: &str) -> &'static [(&'static str, &'static str)] {
			match Domain {
				#(#KindArms)*
				_ => &[],
			}
		}

		/// Whether `Domain` claims `MethodName` under its claim kind.
		pub fn Matches(Domain: &str, MethodName: &str) -> bool {
			Kinds(Domain).iter().any(|(Method, Kind)| match *Kind {
				"Exact" => *Method == MethodName,
				"Prefix" => MethodName.starts_with(Method),
				"Suffix" => MethodName.ends_with(Method),
				"Gate" => true,
				_ => false,
			})
		}

		/// Whether any domain claims `MethodName`.
		pub fn Claimed(MethodName: &str) -> bool {
			Rows.iter().any(|Row| {
				let (_, Method, Kind) = *Row;
				match Kind {
					"Exact" => Method == MethodName,
					"Prefix" => MethodName.starts_with(Method),
					"Suffix" => MethodName.ends_with(Method),
					"Gate" => true,
					_ => false,
				}
			})
		}

		/// The first domain whose claim accepts `MethodName`.
		pub fn Domain(MethodName: &str) -> Option<&'static str> {
			Rows.iter().find_map(|Row| {
				let (Domain, Method, Kind) = *Row;
				match Kind {
					"Exact" if Method == MethodName => Some(Domain),
					"Prefix" if MethodName.starts_with(Method) => Some(Domain),
					"Suffix" if MethodName.ends_with(Method) => Some(Domain),
					_ => None,
				}
			})
		}
	};

	Ok(Hosted::Code::Pretty::Fn(
		Tokens,
		"// Effect claims derived by Maintain Build Mountain from Rest's \
		 effectClaims fact.\n// Do not edit by hand.\n",
	))
}

use std::collections::BTreeMap;

use std::fmt::Write as _;

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;
use proc_macro2::TokenStream;
use quote::quote;

use crate::Build::Transaction::Mountain::Fact::EffectClaims::Facts::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::EffectClaims::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::EffectClaims::EmitEffectClaims::Fn as EmitEffectClaims;
use crate::Build::Transaction::Mountain::Fact::EffectClaims::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;
