//! # Build::Driver::Export::Bundle::NonEmpty: Whether an optional string carries a value after trimming whitespace.

/// Whether an optional string carries a value after trimming whitespace.
pub(crate) fn Fn(Value:&Option<String>) -> bool {

	Value.as_deref().is_some_and(|Each| !Each.trim().is_empty())
}

use crate::Build::Driver::{
	Export::{
		Hook::{
			Build::Fn as Build,
		},
	},
};

use self::Fn as NonEmpty;
