//! # Derivation::ReactorDescriptors::Parse_Channels: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Parse_Channels` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Parse the `DefineChannels! { Variant => "wire", ... }` table.
pub(super) fn Fn(Source: &str) -> Result<Vec<Channel_Entry>, String> {
	let File =
		syn::parse_file(Source).map_err(|Why| format!("Channel.rs: {Why}"))?;

	for Item in &File.items {
		let syn::Item::Macro(Invocation) = Item else {
			continue;
		};

		if !Invocation
			.mac
			.path
			.segments
			.last()
			.is_some_and(|Segment| Segment.ident == "DefineChannels")
		{
			continue;
		}

		return Ok(syn::parse::Parser::parse2(syn::punctuated::Punctuated::<
			Channel_Entry,

			syn::Token![,],

		>::parse_terminated, Invocation.mac.tokens.clone())
				.map_err(|Why| format!("DefineChannels!: {Why}"))?
			.into_iter()
			.map(|Each| Channel_Entry { Variant:Each.Variant, Wire:Each.Wire })
			.collect());
	}

	Err(String::from("Channel.rs: DefineChannels! table not found"))
}


use super::Channel_Entry::Struct as Channel_Entry;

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
