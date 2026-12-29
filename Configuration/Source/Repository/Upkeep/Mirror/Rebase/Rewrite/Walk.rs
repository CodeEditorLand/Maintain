//! # Repository::Upkeep::Mirror::Rebase::Rewrite::Walk: The commits `Patch` carries that `Mirror` does not, oldest first.

/// The commits `Patch` carries that `Mirror` does not, oldest first.
pub(crate) fn Fn(
	Handle:&git2::Repository,

	From:git2::Oid,

	Onto:git2::Oid,
) -> Result<Vec<git2::Oid>, String> {
	let mut Walk = M!(Handle.revwalk() |> Context("revwalk"))?;

	Walk.push(From).map_err(|Cause| format!("walk {}: {}", From, Cause))?;

	Walk.hide(Onto).map_err(|Cause| format!("walk {}: {}", Onto, Cause))?;

	let mut Found:Vec<git2::Oid> = Walk.filter_map(|Each| Each.ok()).collect();

	Found.reverse();

	Ok(Found)
}

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Report;
