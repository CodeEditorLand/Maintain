//! # Build::Transaction::Bundle::Handoff::Safe_URL_Path: Whether `Value` is a safe absolute URL path with no `.`/`..` segments.

/// Whether `Value` is a safe absolute URL path with no `.`/`..` segments.
pub(crate) fn Fn(Value:&str) -> bool {

	if !Value.starts_with('/') {
		return false;
	}

	Value.bytes().all(|Each| {
		Each.is_ascii_alphanumeric()

			|| matches!(Each, b'.' | b'_' | b'~' | b'-' | b'/')
	}) && Value.split('/').all(|Segment| Segment != "." && Segment != "..")
}

use crate::Build::{
	Transaction::Bundle::{
		Contract::{
			Handoff::ContractHandoff as Handoff,
		},
	},
};

use self::Fn as Safe_URL_Path;
