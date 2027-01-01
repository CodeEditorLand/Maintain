//! # Build::Resolution::Variant::Overlay::Unquote: Strip one pair of matching quotes from an env value.

/// Strip one pair of matching quotes from an env value.
pub(crate) fn Fn(Value:&str) -> String {

	if Value.len() >= 2
		&& ((Value.starts_with('"') && Value.ends_with('"'))
			|| (Value.starts_with('\'') && Value.ends_with('\'')))

	{
		Value[1..Value.len() - 1].to_string()
	} else {
		Value.to_string()
	}
}

use crate::Build::Resolution::Variant::{
	Resolution::{
		Resolution::ResolutionResolutionRow as Resolution,
	},
};

use self::Fn as Unquote;
