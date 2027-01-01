//! # Build::Resolution::Variant::Route::Canonical_Route: Canonicalise a Wind route id (`R1`..`R43`) or preset name; `None` when it is

/// Canonicalise a Wind route id (`R1`..`R43`) or preset name; `None` when it is
/// neither.
pub fn Fn(Name:&str) -> Option<String> {

	let Trimmed = Name.trim();

	if let Some(Digits) = Trimmed.to_ascii_lowercase().strip_prefix('r') {
		if !Digits.is_empty()

			&& Digits.chars().all(|Each| Each.is_ascii_digit())

		{
			let Number:u32 = Digits.parse().ok()?;

			if (1..=43).contains(&Number) {
				return Some(format!("R{Number}"));
			}

			return None;
		}
	}

	Presets()
		.iter()
		.map(String::as_str)
		.find(|Each| Each.eq_ignore_ascii_case(Trimmed))
		.map(str::to_string)
}

use crate::Build::Resolution::Variant::{
	Resolution::{
		Resolution::ResolutionResolutionRow as Resolution,
	},
	Route::{
		Presets::List as Presets,
	},
};

use self::Fn as Canonical_Route;
