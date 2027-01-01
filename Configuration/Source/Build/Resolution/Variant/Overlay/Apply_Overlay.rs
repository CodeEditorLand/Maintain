//! # Build::Resolution::Variant::Overlay::Apply_Overlay: Apply one `.env.Land.<Flavor>` overlay to the resolved environment.

/// Apply one `.env.Land.<Flavor>` overlay to the resolved environment.
pub(crate) fn Fn(
	LandRoot:&Path,

	Name:&str,

	Environment:&mut BBTreeMap<String, String>,
) -> ErrorResultType<()> {

	let At = LandRoot.join(format!(".env.Land.{Name}"));

	let Text = Hosted::Scan::File::Text(&At).map_err(|Cause| {
		RuntimeErrorEnum::Refused(format!(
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
			RuntimeErrorEnum::Refused(format!(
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

use std::path::{
	Path,
};

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use crate::Build::Resolution::Variant::{
	Overlay::Unquote::Fn as Unquote,
	Resolution::{
		Resolution::ResolutionResolutionRow as Resolution,
	},
};

use self::Fn as Apply_Overlay;
