//! # Derive::DTO::Parse::Is_Test: Whether an item carries `#[cfg(test)]`.
//!
//! ## Contract
//!
//! - `Fn`: Whether an item carries `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Parse`; the parent module owns the shared
//!   contract.

/// Whether an item carries `#[cfg(test)]`.
pub(crate) fn Fn(Attrs:&[Attribute]) -> bool {

	Attrs.iter().any(|Attr| {
		Attr.path().is_ident("cfg")

			&& Attr.to_token_stream().to_string().contains("test")
	})
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use syn::{
	Attribute,
	Fields,
	GenericArgument,
	Item,
	Lit,
	LitStr,
	PathArguments,
	Type,
	parse::Parser as _,
};

use quote::ToTokens;
