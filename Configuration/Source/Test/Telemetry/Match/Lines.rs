//! # Test::Telemetry::Match::Lines: The first three lines of `At` that carry a forbidden name.

/// The first three lines of `At` that carry a forbidden name.
pub(crate) fn Fn(At:&Path) -> Vec<String> {
	let Text = match Hosted::Scan::File::Text(At) {
		Ok(Text) => Text,

		Err(_) => return Vec::new(),
	};

	let mut Out:Vec<String> = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		let Lower = Line.to_lowercase();

		match crate::Test::Telemetry::Config::Patterns::Const.iter().any(
			|(Pattern, Case)| {
				match Case {
					true => Lower.contains(Pattern),

					false => Line.contains(Pattern),
				}
			},
		) {
			true => Out.push(format!("{}: {}", Index + 1, Line.trim())),

			false => {},
		}

		if Out.len() == 3 {
			break;
		}
	}

	Out
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::Walk::Entry::Struct as Entry;
