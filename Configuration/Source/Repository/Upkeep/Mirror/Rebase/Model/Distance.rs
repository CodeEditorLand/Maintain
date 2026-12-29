//! # Repository::Upkeep::Mirror::Rebase::Model::Distance: How far one repository's two branches sit apart, and the commits they name.

/// How far one repository's two branches sit apart, and the commits they name.
pub(crate) struct Struct {
	/// Commits `Patch` carries that `Mirror` does not.
	pub(crate) Ahead:usize,

	/// Commits `Mirror` carries that `Patch` does not.
	pub(crate) Behind:usize,

	/// The commit `Patch` names.
	pub(crate) From:git2::Oid,

	/// The commit `Mirror` names.
	pub(crate) Onto:git2::Oid,
}

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Report;
