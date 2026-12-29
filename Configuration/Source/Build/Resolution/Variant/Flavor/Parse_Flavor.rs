//! # Build::Resolution::Variant::Flavor::Parse_Flavor: Parse a `+` or `,` separated flavor expression into canonical names.

/// Parse a `+` or `,` separated flavor expression into canonical names.
pub(crate) fn Fn(Spec:&str) -> Type<Vec<String>> {
	let mut Out:Vec<String> = Vec::new();

	for Raw in Spec.split(['+', ',']) {
		let Name = Raw.trim();

		if Name.is_empty() {
			continue;
		}

		let Known = Flavors
			.iter()
			.copied()
			.find(|Each| Each.eq_ignore_ascii_case(Name))
			.ok_or_else(|| {
				Enum::Refused(format!(
					"Unknown Flavor '{Name}'. Known flavors: {}",
					Flavors.join(", ")
				))
			})?;

		if !Out.iter().any(|Each| Each == Known) {
			Out.push(Known.to_string());
		}
	}

	Ok(Out)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Resolution::Variant::{
		Flavor::{
			Default_Flavor::Fn as Default_Flavor,
			Exclusive::Const as Exclusive,
			Find_Shell::Fn as Find_Shell,
			Flavors::Const as Flavors,
			Looks_Like_Flavor::Fn as Looks_Like_Flavor,
			Validate_Flavor::Fn as Validate_Flavor,
		},
		Overlay::{Apply_Overlay::Fn as Apply_Overlay, Unquote::Fn as Unquote},
		Resolution::{
			Default_Profile::Fn as Default_Profile,
			Print::Fn as Print,
			Resolution::Struct as Resolution,
			Resolve::Fn as Resolve,
		},
		Route::{
			Canonical_Route::Fn as Canonical_Route,
			Presets::Const as Presets,
			Route_Env::Fn as Route_Env,
			Route_Of::Fn as Route_Of,
			Shells::Fn as Shells,
		},
		Shell::{
			Apply_Shell::Fn as Apply_Shell,
			Digest_Of::Fn as Digest_Of,
			Shell_Page::Fn as Shell_Page,
			Workbench_Entry::Fn as Workbench_Entry,
		},
	},
};
use self::Fn as Parse_Flavor;
