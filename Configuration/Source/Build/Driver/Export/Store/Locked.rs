//! # Build::Driver::Export::Store::Locked: Whether a store error is the redb file-lock refusal.

/// Whether a store error is the redb file-lock refusal.
pub(crate) fn Fn(Cause:&str) -> bool {

	Tabular::Storage::Open::Lock::Locked::Fn(Cause)
}

use crate::Build::Driver::{
	Export::{
		Hook::{
			Build::Fn as Build,
		},
	},
};

use self::Fn as Locked;
