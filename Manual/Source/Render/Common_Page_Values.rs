//! # Manual::Render::Common_Page_Values: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Common_Page_Values` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(
	Title: &str,

	Icon: &str,

	Nav_Prefix: &str,
) -> BBTreeMap<String, String> {
	let mut Values: BBTreeMap<String, String> = BBTreeMap::new();

	Values.insert(String::from("Title"), Title.to_string());

	Values.insert(String::from("Icon"), Icon.to_string());

	Values.insert(
		String::from("Notice"),
		Provenance().Markdown_Preamble().trim_end().to_string(),
	);

	Values.insert(String::from("Nav"), Nav(Nav_Prefix));

	Values
}

use bbtree::unsync::BBTreeMap;

use crate::{Provenance};

use super::Nav::Fn as Nav;
