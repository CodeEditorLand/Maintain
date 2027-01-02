//! # Build::Pipeline::Digest::Manual_Inputs_Digest: digest the manual stage
//! semantic inputs

pub(crate) fn Fn(Root: &Path) -> Option<String> {
	let Catalog = crate::Manual::Catalog::Fn(Root).ok()?;

	let Catalog_JSON = ::Manual::JSON::Fn(&Catalog).ok()?;

	let Input = ::Manual::Pages::Input_Digest(&Catalog, &Catalog_JSON).ok()?;

	let Output = Declared_Output_State(Root, &[::Manual::Paths::Root]);

	Some(Combine(&[&Input, &Output]))
}

use std::path::Path;

use crate::Build::Pipeline::{
	Digest::{
		Combine::Fn as Combine,
		Declared_Output_State::Fn as Declared_Output_State,
	},
};
