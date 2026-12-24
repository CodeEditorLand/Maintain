//! # Build::Driver::Substitute::Hook::Contract: the `contract` hook
//!
//! ## Contract
//!
//! - `Fn(Context:&Context) -> Result<Outcome, String>`: render
//!   `Target/Substitute/Contract.rs` from the service's boundary schemas (one
//!   `pub trait` per schema with one `fn` per unique public method, property
//!   notes as doc comments) or, when no boundary schema rows exist, from the
//!   `Editor` plan pilot (lowered types as Rust structs with operation doc
//!   comments), formatting the `quote!` tokens through
//!   `Hosted::Code::Pretty::Fn` under a provenance header.
//! - `MUST` attach operation notes to the struct as doc comments so
//!   `Hook::Lower` reads them back (`/// operation Type::Operation`).
//!
//! ## Limits
//!
//! - Only the `Editor` plan is supported as the no-schema pilot.
//! - Does not validate the rendered contract beyond what `Pretty::Fn` parses;
//!   an invalid schema or field identifier aborts through `format_ident!`.

/// The `contract` hook: render the contract into
/// `Target/Substitute/Contract.rs` - from the service's boundary schemas
/// (each schema as a `pub trait` with one `fn` per unique method and doc
/// comments for properties and other members), or, when the boundary carries
/// no schema rows, the `Editor` plan pilot (lowered types as Rust structs
/// plus operation doc comments).
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {
	let Boundaries = M!(Store::Interface::Boundary::Read(&Context.Knowledge) |> Default);

	let Schema_Ids:Vec<String> = M!(Boundaries
		.iter()
		.find(|Each| Each.Service == Context.Service)
		.map(|Each| Each.Schemas.clone())
		|> Default);

	let All_Schemas = M!(crate::Build::Contract::Fact::Read::Fn(&Context.Knowledge, "schemas", Store::Contract::Schema::Read) |> Default);

	let Own:Vec<&Store::Contract::Schema::Type> = All_Schemas
		.iter()
		.filter(|Each| Schema_Ids.iter().any(|ID| ID == &Each.ID))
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

		let Tokens = quote! { #(#Traits)* };

		let Out = Hosted::Code::Pretty::Fn(Tokens, &Header.Finish());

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

	let Plan =
		M!(Let_Some(Plans.iter().find(|Each| Each.ID == "Editor"), Plan, {
			return Err(String::from(
				"contract refused: plan `Editor` is absent from the store",
			));
		}));

	let Value:serde_json::Value = serde_json::from_str(&Plan.Text)
		.map_err(|Cause| format!("contract refused: plan text: {Cause}"))?;

	let Types = M!(Value
		.pointer("/Module/Type")
		.and_then(|Each| Each.as_array())
		.cloned()
		|> Default);

	if Types.is_empty() {
		return Err(String::from(
			"contract refused: plan `Editor` carries no Module.Type",
		));
	}

	let Schemas = Schema_Ids.len();

	let mut Header = Hosted::Text::Builder::Struct::New();

	Header.Line(&Hosted::Provenance::Line::Fn(Producer));

	Header.Line(&format!("// contract for {}", Context.Service));

	Header.Line("// from plan Editor");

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

	let Tokens = quote! { #(#Types_Tokens)* };

	let Out = Hosted::Code::Pretty::Fn(Tokens, &Header.Finish());

	Write_Contract(Context, &Out)?;

	Ok(Outcome {
		Command:String::from("Contract::Derive"),

		Digest:Projective::File::Digest_Of::Fn(&Out),

		Gate:String::from("plan Editor present"),

		Receipt:String::new(),
	})
}

use std::path::PathBuf;
use bbtree::unsync::BBTreeMap;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Contract;
use crate::Build::Driver::Substitute::Contract::Producer::Const as Producer;
use crate::Build::Driver::Substitute::Contract::Context::Struct as Context;
use crate::Build::Driver::Substitute::Hook::Resolve::Fn as Resolve;
use crate::Build::Driver::Substitute::Render::Rust_Type::Fn as Rust_Type;
use crate::Build::Driver::Substitute::Render::Ident::Fn as Ident;
use crate::Build::Driver::Substitute::Render::Write_Contract::Fn as Write_Contract;
use crate::Build::Driver::Substitute::Contract::Modifiers::Const as Modifiers;
use crate::Build::Driver::Substitute::Render::Member_Name::Fn as Member_Name;
use crate::Build::Driver::Substitute::Render::Visible::Fn as Visible;
use crate::Build::Driver::Substitute::Hook::Lower::Fn as Lower;
use crate::Build::Driver::Substitute::Hook::Wire::Fn as Wire;
use crate::Build::Driver::Substitute::Hook::Verify::Fn as Verify;
use crate::Build::Driver::Substitute::Hook::Settle::Fn as Settle;
use crate::Build::Driver::Substitute::Pipeline::Handler_For::Fn as Handler_For;
use crate::Build::Driver::Substitute::Pipeline::Run::Fn as Run;
use crate::Build::Driver::Substitute::Pipeline::CLI::Fn as CLI;
