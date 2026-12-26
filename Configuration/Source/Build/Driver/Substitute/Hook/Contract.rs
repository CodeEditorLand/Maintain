//! # Build::Driver::Substitute::Hook::Contract: the `contract` hook
//!
//! ## Contract
//!
//! - `Fn(Context:&Context) -> Result<Outcome, String>`: render
//!   `Target/Substitute/Contract.rs` from the service's boundary schemas (one
//!   `pub trait` per schema with one `fn` per unique public method, property
//!   notes as doc comments) or, when no boundary schema rows exist, from a
//!   stored derivation plan (lowered types as Rust structs with operation doc
//!   comments), formatting the `quote!` tokens through
//!   `Hosted::Code::Pretty::Fn` under a provenance header.
//! - The plan is chosen from the store's `Plan` rows: first the plan whose
//!   `Module.Type` declares the service symbol, then the `Editor` plan, then
//!   any plan carrying at least one `Module.Type` entry. The chosen plan's id
//!   is printed in the contract header and named in the outcome gate.
//! - `MUST` attach operation notes to the struct as doc comments so
//!   `Hook::Lower` reads them back (`/// operation Type::Operation`).
//!
//! ## Limits
//!
//! - Does not validate the rendered contract beyond what `Pretty::Fn` parses;
//!   an invalid schema or field identifier aborts through `format_ident!`.

/// The `contract` hook: render the contract into
/// `Target/Substitute/Contract.rs` - from the service's boundary schemas
/// (each schema as a `pub trait` with one `fn` per unique method and doc
/// comments for properties and other members), or, when the boundary carries
/// no schema rows, a stored derivation plan (lowered types as Rust structs
/// plus operation doc comments).
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {
	let Boundaries =
		M!(Store::Interface::Boundary::Read(&Context.Knowledge) |> Default);

	let Schema_IDs:Vec<String> = M!(Boundaries
		.iter()
		.find(|Each| Each.Service == Context.Service)
		.map(|Each| Each.Schemas.clone())
		|> Default);

	let All_Schemas = M!(crate::Build::Contract::Fact::Read::Fn(&Context.Knowledge, "schemas", Store::Contract::Schema::Read) |> Default);

	let Own:Vec<&Store::Contract::Schema::Type> = All_Schemas
		.iter()
		.filter(|Each| Schema_IDs.iter().any(|ID| ID == &Each.ID))
		.collect();

	if !Own.is_empty() {
		let Members_Count:usize =
			Own.iter().map(|Each| Each.Members.len()).sum();

		let mut Header = Hosted::Text::Builder::Struct::New();

		Header.Line(&Hosted::Provenance::Line::Fn(Producer));

		Header.Line(&format!("// contract for {}", Context.Service));

		Header.Line(&format!(
			"// from boundary schemas: {} schema(s), {Members_Count} member(s)",
			Own.len()
		));

		let mut Traits:Vec<TokenStream> = Vec::new();

		for Each in &Own {
			let Trait_Name = format_ident!("{}", Each.Name);

			let mut Seen:Vec<String> = Vec::new();

			let mut Notes:Vec<TokenStream> = Vec::new();

			let mut Methods:Vec<TokenStream> = Vec::new();

			for Member in &Each.Members {
				if !Visible(Member) {
					continue;
				}

				let Name = Member_Name(Member);

				match Member.Kind.as_str() {
					"method" | "construct" | "call" | "index" => {
						if Seen.contains(&Name) {
							continue;
						}

						Seen.push(Name.clone());

						let Method = format_ident!("{}", Ident(&Name));

						let Note = format!(
							" {}",
							Member
								.Signature
								.chars()
								.take(80)
								.collect::<String>()
						);

						Methods.push(quote! {
							#[doc = #Note]
							fn #Method(&self);
						});
					},

					"property" => {
						if Seen.contains(&Name) {
							continue;
						}

						Seen.push(Name.clone());

						let Note = format!(
							" property {}: {}",
							Name,
							Member
								.Signature
								.chars()
								.take(80)
								.collect::<String>()
						);

						Notes.push(quote! { #[doc = #Note] });
					},

					Other => {
						let Note = format!(" {Other} {}", Member.Name);

						Notes.push(quote! { #[doc = #Note] });
					},
				}
			}

			Traits.push(quote! {
				#(#Notes)*
				pub trait #Trait_Name {
					#(#Methods)*
				}
			});
		}

		let Out =
			Hosted::Code::Pretty::Fn(quote! { #(#Traits)* }, &Header.Finish());

		Write_Contract(Context, &Out)?;

		return Ok(Outcome {
			Command:String::from("Schema::Members"),

			Digest:Projective::File::Digest_Of::Fn(&Out),

			Gate:String::from("boundary schemas present"),

			Receipt:String::new(),
		});
	}

	let Plans = Store::Build::Plan::Read(&Context.Knowledge)
		.map_err(|Cause| format!("contract refused: {Cause}"))?;

	// Prefer the plan that actually declares the service symbol; fall back to
	// the Editor plan, then to any plan carrying a Module.Type array. This
	// keeps the no-schema path working for every stored derivation plan
	// instead of only the Editor pilot.
	let Plan = match Plans
		.iter()
		.find(|Each| Declares_Symbol(&Each.Text, &Context.Symbol))
		.or_else(|| Plans.iter().find(|Each| Each.ID == "Editor"))
		.or_else(|| Plans.iter().find(|Each| Carries_Types(&Each.Text)))
	{
		Some(Plan) => Plan,

		None => {
			return Err(format!(
				"contract refused: no stored plan declares `{}` in Module.Type \
				 (plans: {})",
				Context.Symbol,
				Plans
					.iter()
					.map(|Each| Each.ID.as_str())
					.collect::<Vec<_>>()
					.join(", ")
			));
		},
	};

	let Value:serde_json::Value = serde_json::from_str(&Plan.Text)
		.map_err(|Cause| format!("contract refused: plan text: {Cause}"))?;

	let Types = M!(Value
		.pointer("/Module/Type")
		.and_then(|Each| Each.as_array())
		.cloned()
		|> Default);

	if Types.is_empty() {
		return Err(format!(
			"contract refused: plan `{}` carries no Module.Type",
			Plan.ID
		));
	}

	let Schemas = Schema_IDs.len();

	let mut Header = Hosted::Text::Builder::Struct::New();

	Header.Line(&Hosted::Provenance::Line::Fn(Producer));

	Header.Line(&format!("// contract for {}", Context.Service));

	Header.Line(&format!("// from plan {}", Plan.ID));

	Header.Line(&format!("// boundary schemas: {Schemas}"));

	let mut Types_Tokens:Vec<TokenStream> = Vec::new();

	for One in &Types {
		let Name = One.get("Name").and_then(|Each| Each.as_str()).unwrap_or("");

		let Struct_Name = format_ident!("{}", Name);

		let mut Fields:Vec<TokenStream> = Vec::new();

		for Field in M!(One
			.get("Field")
			.and_then(|Each| Each.as_array())
			.cloned()
			|> Default)
		{
			let Field_Name =
				Field.get("Name").and_then(|Each| Each.as_str()).unwrap_or("");

			let Field_Ident = format_ident!("{}", Field_Name);

			let Field_Type:TokenStream = Rust_Type(
				Field
					.get("Type")
					.and_then(|Each| Each.as_str())
					.unwrap_or("String"),
			)
			.parse()
			.map_err(|Cause| {
				format!(
					"contract refused: field type for `{Name}::{Field_Name}`: \
					 {Cause}"
				)
			})?;

			Fields.push(quote! {
				pub #Field_Ident: #Field_Type,
			});
		}

		let mut Operations:Vec<TokenStream> = Vec::new();

		for Operation in M!(One
			.get("Operation")
			.and_then(|Each| Each.as_array())
			.cloned()
			|> Default)
		{
			let Operation_Name = Operation
				.get("Name")
				.and_then(|Each| Each.as_str())
				.unwrap_or("");

			let Note = format!(" operation {Name}::{Operation_Name}");

			Operations.push(quote! { #[doc = #Note] });
		}

		Types_Tokens.push(quote! {
			#(#Operations)*
			pub struct #Struct_Name {
				#(#Fields)*
			}
		});
	}

	let Out = Hosted::Code::Pretty::Fn(
		quote! { #(#Types_Tokens)* },
		&Header.Finish(),
	);

	Write_Contract(Context, &Out)?;

	Ok(Outcome {
		Command:String::from("Contract::Derive"),

		Digest:Projective::File::Digest_Of::Fn(&Out),

		Gate:format!("plan {} present", Plan.ID),

		Receipt:String::new(),
	})
}

/// Whether one plan's `Module.Type` array declares a type named `Symbol`.
fn Declares_Symbol(Text:&str, Symbol:&str) -> bool {
	let Ok(Value) = serde_json::from_str::<serde_json::Value>(Text) else {
		return false;
	};

	Value
		.pointer("/Module/Type")
		.and_then(|Each| Each.as_array())
		.map(|Types| {
			Types.iter().any(|Each| {
				Each.get("Name").and_then(|Name| Name.as_str()) == Some(Symbol)
			})
		})
		.unwrap_or(false)
}

/// Whether one plan carries at least one `Module.Type` entry.
fn Carries_Types(Text:&str) -> bool {
	let Ok(Value) = serde_json::from_str::<serde_json::Value>(Text) else {
		return false;
	};

	Value
		.pointer("/Module/Type")
		.and_then(|Each| Each.as_array())
		.map(|Types| !Types.is_empty())
		.unwrap_or(false)
}

#[cfg(test)]
mod Tests {
	use super::*;

	/// The selector finds the plan that declares the demanded symbol.
	#[test]
	fn FindsPlanDeclaringSymbol() {
		let Editor = r#"{"Module":{"Type":[{"Name":"Position"}]}}"#;

		let Range =
			r#"{"Module":{"Type":[{"Name":"Range"},{"Name":"Position"}]}}"#;

		assert!(Declares_Symbol(Editor, "Position"));

		assert!(!Declares_Symbol(Editor, "Range"));

		assert!(Declares_Symbol(Range, "Range"));

		assert!(Carries_Types(Editor));

		assert!(!Carries_Types(r#"{"Module":{"Type":[]}}"#));

		assert!(!Carries_Types("not JSON"));
	}
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::Build::Driver::{
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
	Substitute::{
		Contract::{
			Context::Struct as Context,
			Modifiers::Const as Modifiers,
			Producer::Const as Producer,
		},
		Hook::{
			Lower::Fn as Lower,
			Resolve::Fn as Resolve,
			Settle::Fn as Settle,
			Verify::Fn as Verify,
			Wire::Fn as Wire,
		},
		Pipeline::{
			CLI::Fn as CLI,
			Handler_For::Fn as Handler_For,
			Run::Fn as Run,
		},
		Render::{
			Ident::Fn as Ident,
			Member_Name::Fn as Member_Name,
			Rust_Type::Fn as Rust_Type,
			Visible::Fn as Visible,
			Write_Contract::Fn as Write_Contract,
		},
	},
};
use self::Fn as Contract;
