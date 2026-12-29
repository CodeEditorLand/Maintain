//! # Build::Resolution::Variant::Overlay::Apply_Overlay: Apply one `.env.Land.<Flavor>` overlay to the resolved environment.

/// Apply one `.env.Land.<Flavor>` overlay to the resolved environment.
pub(crate) fn Fn(
	LandRoot:&Path,

	Name:&str,

	Environment:&mut BBTreeMap<String, String>,
) -> Type<()> {
	let At = LandRoot.join(format!(".env.Land.{Name}"));

	let Text = std::fs::read_to_string(&At).map_err(|Cause| {
		Enum::Refused(format!(
			"Flavor overlay {Name} is unreadable at {}: {Cause}",
			At.display()
		))
	})?;

	for (Index, Raw) in Text.lines().enumerate() {
		let Trimmed = Raw.trim();

		if Trimmed.is_empty() || Trimmed.starts_with('#') {
			continue;
		}

		let Trimmed = Trimmed.strip_prefix("export ").unwrap_or(Trimmed).trim();

		let (Key, Value) = Trimmed.split_once('=').ok_or_else(|| {
			Enum::Refused(format!(
				"{}:{}: expected key=value",
				At.display(),
				Index + 1
			))
		})?;

		let Value = Unquote(Value.trim());

		Environment.insert(Key.trim().to_string(), Value);
	}

	Ok(())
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
			Parse_Flavor::Fn as Parse_Flavor,
			Validate_Flavor::Fn as Validate_Flavor,
		},
		Overlay::Unquote::Fn as Unquote,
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
use self::Fn as Apply_Overlay;
