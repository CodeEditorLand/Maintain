//! # Repository::Upkeep::Mirror::Rebase::Check::Dirty: Whether the work tree has any change other than an untracked path.

/// Whether the work tree has any change other than an untracked path.
pub(crate) fn Fn(Target:&crate::Repository::Struct) -> Type<bool> {
	let Changes = crate::Repository::Read::State::Status::Fn(Target)?;

	Ok(Changes.iter().any(|Each| {
		!matches!(
			Each.Kind,
			crate::Repository::Read::State::Change::Kind::Enum::Untracked
		)
	}))
}

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Report;
