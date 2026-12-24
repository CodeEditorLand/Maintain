//! # Build::Driver::Substitute::Hook::Contract: The `contract` hook: render the contract into

/// The `contract` hook: render the contract into
/// `Target/Substitute/Contract.rs` - from the service's boundary schemas
/// (each schema as a `pub trait` with one `fn` per unique method and comments
/// for properties and other members), or, when the boundary carries no schema
/// rows, the `Editor` plan pilot (lowered types as Rust structs plus
/// operation comments).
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

		let mut Out = Hosted::Text::Builder::Struct::New();

		Out.Line(&Hosted::Provenance::Line::Fn(Producer));

		Out.Line(&format!("// contract for {}", Context.Service));

		Out.Line(&format!(
			"// from boundary schemas: {} schema(s), {Members_Count} member(s)",
			Own.len()
		));

		Out.Line("");

		for Each in &Own {
			Out.Line(&format!("pub trait {} {{", Each.Name));

			let mut Seen:Vec<String> = Vec::new();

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

						Out.Line(&format!(
							"	fn {}(&self); // {}",
							Ident(&Name),
							Member
								.Signature
								.chars()
								.take(80)
								.collect::<String>()
						));
					},

					"property" => {
						if Seen.contains(&Name) {
							continue;
						}

						Seen.push(Name.clone());

						Out.Line(&format!(
							"	// property {}: {}",
							Name,
							Member
								.Signature
								.chars()
								.take(80)
								.collect::<String>()
						));
					},

					Other => {
						Out.Line(&format!("	// {Other} {}", Member.Name));
					},
				}
			}

			Out.Line("}");

			Out.Line("");
		}

		let Out = Out.Finish();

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

	let mut Out = Hosted::Text::Builder::Struct::New();

	Out.Line(&Hosted::Provenance::Line::Fn(Producer));

	Out.Line(&format!("// contract for {}", Context.Service));

	Out.Line("// from plan Editor");

	Out.Line(&format!("// boundary schemas: {Schemas}"));

	Out.Line("");

	for One in &Types {
		let Name = One.get("Name").and_then(|Each| Each.as_str()).unwrap_or("");

		Out.Line(&format!("pub struct {Name} {{"));

		for Field in M!(One
			.get("Field")
			.and_then(|Each| Each.as_array())
			.cloned()
			|> Default)
		{
			let Field_Name =
				Field.get("Name").and_then(|Each| Each.as_str()).unwrap_or("");

			Out.Line(&format!(
				"	pub {Field_Name}: {},",
				Rust_Type(
					Field
						.get("Type")
						.and_then(|Each| Each.as_str())
						.unwrap_or("String")
				)
			));
		}

		Out.Line("}");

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

			Out.Line(&format!("// operation {Name}::{Operation_Name}"));
		}

		Out.Line("");
	}

	let Out = Out.Finish();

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
