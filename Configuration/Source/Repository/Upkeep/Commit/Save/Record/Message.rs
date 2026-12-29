//! # Repository::Upkeep::Commit::Save::Record::Message: The message one group's commit carries.

/// The message one group's commit carries.
pub(crate) fn Fn(Directory:&str, Files:&[String]) -> String {
	let mut Out = format!(
		"save({}): {} file(s)",
		crate::Repository::Upkeep::Commit::Save::Group::Label::Fn(Directory),
		Files.len()
	);

	for Each in Files {
		Out.push_str("\n\n- ");

		Out.push_str(Each);
	}

	Out
}

use std::{env, fs, path::Path};

use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Report;
