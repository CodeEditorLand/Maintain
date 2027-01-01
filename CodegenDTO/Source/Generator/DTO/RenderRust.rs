//! # CodegenDTO::Generator::DTO::RenderRust: render the Mountain alias module of one family
//!
//! ## Contract
//!
//! - `Fn(Project:&Project, Family:&Family_Model) -> Type<String>`: render the
//!   Mountain DTO aliases of one family (`pub type` rows inside a module tree
//!   mirroring the Mountain source paths) from `quote!` tokens through
//!   `Store::Build::Emit::Render::Fn`.
//! - `MUST` build the aliases from the `Classification.Mapped` rows, never from
//!   a second DTO list.
//! - Refuses a Common target path or quoted token that does not parse as
//!   `Enum::Manifest`.
//!
//! ## Limits
//!
//! - A `Mode: "Adapt"` row still aliases the Common target and the call site
//!   owns the adaptation.
//! - The generated Mountain alias tree is compiled from `Mountain`'s
//!   `Generated_DTO` module tree; the aliases are still a declaration ledger
//!   consumed by the migration, not a runtime adapter.

/// Render the Mountain alias module of one family.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the Common target path or the quoted tokens
/// do not parse.
pub fn Fn(Project:&Project, Family:&Family_Model) -> ErrorResultType<String> {

	let mut Root = super::Alias::Node::AliasNode::default();

	let mut Count = 0usize;

	for Row in &Project.Classification.Mapped {
		let Parts:Vec<&str> = Row.Common.split("::").collect();

		if Parts.len() < 3 || Parts[1] != "DTO" || Parts[0] != Family.Name {
			continue;
		}

		let mut Target = String::from("Common::");

		let _ = write!(Target, "{}::DTO::{}", Parts[0], Parts[2..].join("::"));

		let Path = Row
			.Path
			.strip_prefix("Element/Mountain/Configuration/Source/")
			.unwrap_or(Row.Path)
			.strip_suffix(".rs")
			.unwrap_or(Row.Path);

		let Segments:Vec<String> = Path.split('/').map(String::from).collect();

		if Segments.is_empty() {
			continue;
		}

		super::Alias::Insert::Fn(&mut Root, &Segments, &Row.Struct, &Target);

		Count += 1;
	}

	let Const = quote! {
		/// The number of Mountain DTO aliases in this generated family.
		pub const MAPPED_COUNT: usize = #Count;
	};

	let Body = super::Alias::Tokens::Fn(&Root);

	let Rendered = Store::Build::Emit::Render::Fn(quote! { #Const #Body })
		.map_err(|Each| {
			let mut Message = String::from("dto: ");

			let _ = write!(Message, "{Each}");

			RuntimeErrorEnum::Manifest(Message)
		})?;

	let mut Header = String::new();

	let _ = write!(
		Header,

		"//! # Generated::DTO::{Name}: Mountain DTO aliases over \
		 `Common::{Name}::DTO`\n\
		 //!\n\
		 //! ## Contract\n\
		 //!\n\
		 //! - Each `pub type` aliases one Mapped Mountain DTO to its Common \
		 target (`Classification.Mapped`).\n\
		 //! - `MAPPED_COUNT` is the number of aliases in this family.\n\
		 //! - `MUST NOT` be edited by hand: `Maintain Codegen DTO` writes this \
		 file.\n\
		 //!\n\
		 //! ## Limits\n\
		 //!\n\
		 //! - A `Mode: \"Adapt\"` row aliases the Common target; the call site \
		 owns the adaptation.\n\
		 //! - The module tree mirrors the Mountain source paths and is included \
		 from `Generated_DTO`.\n\
		 //!\n\
		 //! Because: the alias ledger is a projection of the classification \
		 manifest over the Common DTO families.\n\n",
		Name = Family.Name
	);

	let _ = write!(Header, "{Rendered}");

	Ok(Header)
}

use std::fmt::Write as _;

use quote::quote;

use ::DeriveDTO::DTO::Model::{
	Family_Model::ModelFamily_Model as Family_Model,
	Project::ModelProject as Project,
};

use ::Generator::Runtime::Error::{RuntimeErrorEnum, Result::ErrorResultType};
