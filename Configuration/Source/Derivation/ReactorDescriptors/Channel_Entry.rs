//! # Derivation::ReactorDescriptors::Channel_Entry: one Reactor descriptor data type
//!
//! ## Contract
//!
//! - `Struct`: the former `ReactorDescriptors::Channel_Entry` struct and its impl verbatim.
//!
//! ## Limits
//!
//! - Data/type leaf only.

/// One `Variant => "wire"` row parsed from `DefineChannels!`.
pub(super) struct Struct {
	pub(super) Variant: String,

	pub(super) Wire: String,
}

impl syn::parse::Parse for Struct {
	fn parse(Input: syn::parse::ParseStream<'_>) -> syn::Result<Self> {
		let Variant: syn::Ident = Input.parse()?;

		Input.parse::<syn::Token![=>]>()?;

		let Wire: syn::LitStr = Input.parse()?;

		Ok(Struct { Variant: Variant.to_string(), Wire: Wire.value() })
	}
}


use super::Input::Struct as Input;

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
