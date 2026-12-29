//! # Test::Telemetry::Match::Hits: The forbidden names one byte sequence contains.

/// The forbidden names one byte sequence contains.
pub(crate) fn Fn(Bytes:&[u8]) -> Vec<String> {
	let Text = String::from_utf8_lossy(Bytes);

	let Folded = Text.to_lowercase();

	let mut Out:Vec<String> = Vec::new();

	for (Pattern, Case) in crate::Test::Telemetry::Config::Patterns::Const {
		let Haystack:&str = match Case {
			true => Folded.as_str(),

			false => Text.as_ref(),
		};

		match Haystack.contains(Pattern) {
			true => Out.push(Pattern.to_string()),

			false => {},
		}
	}

	Out
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Walk::Entry::Struct as Entry;
