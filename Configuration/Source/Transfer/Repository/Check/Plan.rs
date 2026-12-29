//! # Transfer::Repository::Check::Plan: Print the call a dry run would make.

/// Print the call a dry run would make.
pub(crate) fn Fn(Source:&str, DestinationOrg:&str) {
	Report::Detail(
		Word::Plan,
		&[&format!(
			"gh api --method POST repos/{}/transfer -f new_owner={}",
			Source, DestinationOrg
		)],
	);
}

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::{
	Command,
	Report,
};
