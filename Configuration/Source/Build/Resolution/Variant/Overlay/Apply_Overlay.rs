//! # Build::Resolution::Variant::Overlay::Apply_Overlay: Apply one `.env.Land.<Flavor>` overlay to the resolved environment.

use std::path::{Path, PathBuf};
use bbtree::unsync::BBTreeMap;
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Apply_Overlay;
use crate::Build::Resolution::Variant::Route::Shells::Fn as Shells;
use crate::Build::Resolution::Variant::Route::Presets::Const as Presets;
use crate::Build::Resolution::Variant::Route::Route_Of::Fn as Route_Of;
use crate::Build::Resolution::Variant::Route::Canonical_Route::Fn as Canonical_Route;
use crate::Build::Resolution::Variant::Route::Route_Env::Fn as Route_Env;
use crate::Build::Resolution::Variant::Flavor::Exclusive::Const as Exclusive;
use crate::Build::Resolution::Variant::Flavor::Flavors::Const as Flavors;
use crate::Build::Resolution::Variant::Flavor::Find_Shell::Fn as Find_Shell;
use crate::Build::Resolution::Variant::Flavor::Looks_Like_Flavor::Fn as Looks_Like_Flavor;
use crate::Build::Resolution::Variant::Flavor::Parse_Flavor::Fn as Parse_Flavor;
use crate::Build::Resolution::Variant::Flavor::Default_Flavor::Fn as Default_Flavor;
use crate::Build::Resolution::Variant::Flavor::Validate_Flavor::Fn as Validate_Flavor;
use crate::Build::Resolution::Variant::Resolution::Resolution::Struct as Resolution;
use crate::Build::Resolution::Variant::Resolution::Resolve::Fn as Resolve;
use crate::Build::Resolution::Variant::Resolution::Print::Fn as Print;
use crate::Build::Resolution::Variant::Resolution::Default_Profile::Fn as Default_Profile;
use crate::Build::Resolution::Variant::Overlay::Unquote::Fn as Unquote;
use crate::Build::Resolution::Variant::Shell::Apply_Shell::Fn as Apply_Shell;
use crate::Build::Resolution::Variant::Shell::Workbench_Entry::Fn as Workbench_Entry;
use crate::Build::Resolution::Variant::Shell::Shell_Page::Fn as Shell_Page;
use crate::Build::Resolution::Variant::Shell::Digest_Of::Fn as Digest_Of;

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
