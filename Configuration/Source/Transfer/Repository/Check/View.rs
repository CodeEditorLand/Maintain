//! # Transfer::Repository::Check::View: Whether `Full` names a repository the caller can see.

/// Whether `Full` names a repository the caller can see.
pub(crate) fn Fn(CWD:&Path, Full:&str) -> bool {
	match Command::Run::Fn("gh", &["repo", "view", Full], CWD) {
		Ok(Done) => Done.Code == 0,

		Err(_) => false,
	}
}

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::{
	Command,
	Report,
};
