//! # Repository::Upkeep::Mirror::Rebase::Resolve::Measure: How far `Patch` sits from `Mirror`, or `None` when either is absent.

/// How far `Patch` sits from `Mirror`, or `None` when either is absent.
pub fn Fn(
	Handle: &git2::Repository,
) -> Option<super::super::Model::Distance::ModelDistance> {
	let Onto = crate::Upkeep::Mirror::Rebase::Resolve::Tip::Fn(
		Handle,
		crate::Upkeep::Mirror::Rebase::Branch::Mirror::Const,
	)?;

	let From = crate::Upkeep::Mirror::Rebase::Resolve::Tip::Fn(
		Handle,
		crate::Upkeep::Mirror::Rebase::Branch::Patch::Const,
	)?;

	let (Ahead, Behind) = Handle.graph_ahead_behind(From, Onto).ok()?;

	Some(super::super::Model::Distance::ModelDistance {
		Ahead,
		Behind,
		From,
		Onto,
	})
}
