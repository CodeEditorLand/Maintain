//! # Repository::Upkeep::Mirror::Rebase::Rewrite::Move: Point `Patch` at `Tip`, carrying the work tree along when it stands there.

/// Point `Patch` at `Tip`, carrying the work tree along when it stands there.
pub(crate) fn Fn(
	Handle:&git2::Repository,

	Target:&crate::Repository::Struct,

	Tip:git2::Oid,
) -> Result<(), String> {
	if crate::Repository::Upkeep::Mirror::Rebase::Resolve::Here::Fn(Handle)
		.as_deref()
		== Some(crate::Repository::Upkeep::Mirror::Rebase::Branch::Patch::Const)
	{
		// The files have to follow the branch, so the tree is checked out
		// before the reference moves: `HEAD` is still the old tip here, which
		// is what makes libgit2 see a difference to write. A checkout that
		// refuses returns with the reference untouched.
		if M!(crate::Repository::Upkeep::Mirror::Rebase::Check::Dirty::Fn(Target) |> Context("status"))?
		{
			return Err(
				"standing on Integration with a modified work tree".to_string()
			);
		}

		let Object = Handle
			.find_object(Tip, None)
			.map_err(|Cause| format!("object {}: {}", Tip, Cause))?;

		let mut Options = git2::build::CheckoutBuilder::new();

		Options.safe();

		M!(Handle
			.checkout_tree(&Object, Some(&mut Options))
			|> Context("checkout"))?;
	}

	Handle.reference("refs/heads/Integration", Tip, true, "Rebase").map_err(
		|Cause| {
			format!(
				"move {}: {}",
				crate::Repository::Upkeep::Mirror::Rebase::Branch::Patch::Const,
				Cause
			)
		},
	)?;

	Ok(())
}

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Report;
