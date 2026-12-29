//! # Repository::Upkeep::Commit::Save::Group::Groups: The staged paths, grouped by directory, deepest first.

/// The staged paths, grouped by directory, deepest first.
pub(crate) fn Fn(Staged:&[String]) -> Vec<(String, Vec<String>)> {
	let mut Map:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for Each in Staged {
		Map.entry(match Path::new(Each).parent() {
			Some(Parent) => Parent.to_string_lossy().into_owned(),

			None => String::new(),
		})
		.or_default()
		.push(Each.clone());
	}

	let mut Groups:Vec<(String, Vec<String>)> = Map.into_iter().collect();

	Groups.sort_by(|Left, Right| {
		crate::Repository::Upkeep::Commit::Save::Group::Depth::Fn(&Right.0)
			.cmp(&crate::Repository::Upkeep::Commit::Save::Group::Depth::Fn(
				&Left.0,
			))
			.then_with(|| Left.0.cmp(&Right.0))
	});

	Groups
}

use std::{env, fs, path::Path};

use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Report;
