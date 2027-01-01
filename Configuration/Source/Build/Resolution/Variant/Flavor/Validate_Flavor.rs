//! # Build::Resolution::Variant::Flavor::Validate_Flavor: Reject mutually exclusive flavor overlays.

/// Reject mutually exclusive flavor overlays.
pub(crate) fn Fn(Selected:&[String]) -> ErrorResultType<()> {

	let Chosen:Vec<&str> = Exclusive
		.iter()
		.copied()
		.filter(|Each| Selected.iter().any(|Name| Name == Each))
		.collect();

	if Chosen.len() > 1 {
		return Err(RuntimeErrorEnum::Refused(format!(
			"Conflicting flavor overlays: {} are mutually exclusive",

			Chosen.join(" + ")
		)));
	}

	Ok(())
}

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use crate::Build::Resolution::Variant::{
	Flavor::{
		Exclusive::Const as Exclusive,
	},
	Resolution::{
		Resolution::ResolutionResolutionRow as Resolution,
	},
};

use self::Fn as Validate_Flavor;
