//! # Build::Resolution::Variant::Flavor::Parse_Flavor: Parse a `+` or `,` separated flavor expression into canonical names.

/// Parse a `+` or `,` separated flavor expression into canonical names.
pub(crate) fn Fn(Spec:&str) -> ErrorResultType<Vec<String>> {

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
				RuntimeErrorEnum::Refused(format!(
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

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use crate::Build::Resolution::Variant::{
	Flavor::{
		Flavors::Const as Flavors,
	},
	Resolution::{
		Resolution::ResolutionResolutionRow as Resolution,
	},
};

use self::Fn as Parse_Flavor;
