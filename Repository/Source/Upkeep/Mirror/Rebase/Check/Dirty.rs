//! # Repository::Upkeep::Mirror::Rebase::Check::Dirty: Whether the work tree has any change other than an untracked path.

/// Whether the work tree has any change other than an untracked path.
pub fn Fn(Target: &crate::RepositoryRepository) -> ErrorResultType<bool> {
	let Changes = crate::Read::State::Status::Fn(Target)?;

	Ok(Changes.iter().any(|Each| {
		!matches!(
			Each.Kind,
			crate::Read::State::Change::Kind::ChangeKindEnum::Untracked
		)
	}))
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
