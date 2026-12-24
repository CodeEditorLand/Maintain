//! # Repository::Upkeep::Mirror::Rebase::Model::Distance: How far one repository's two branches sit apart, and the commits they name.

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use crate::Runtime::{Error::Result::Type, Report};

/// How far one repository's two branches sit apart, and the commits they name.
pub(crate) struct Struct {
	/// Commits `Patch` carries that `Mirror` does not.
	Ahead:usize,

	/// Commits `Mirror` carries that `Patch` does not.
	Behind:usize,

	/// The commit `Patch` names.
	From:git2::Oid,

	/// The commit `Mirror` names.
	Onto:git2::Oid,
}
