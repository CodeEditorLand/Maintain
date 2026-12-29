//! # Repository::Upkeep::Mirror::Rebase::Resolve::Measure: How far `Patch` sits from `Mirror`, or `None` when either is absent.

/// How far `Patch` sits from `Mirror`, or `None` when either is absent.
pub(crate) fn Fn(
	Handle:&git2::Repository,
) -> Option<super::super::Model::Distance::Struct> {
	let Onto = crate::Repository::Upkeep::Mirror::Rebase::Resolve::Tip::Fn(
		Handle,
		crate::Repository::Upkeep::Mirror::Rebase::Branch::Mirror::Const,
	)?;

	let From = crate::Repository::Upkeep::Mirror::Rebase::Resolve::Tip::Fn(
		Handle,
		crate::Repository::Upkeep::Mirror::Rebase::Branch::Patch::Const,
	)?;

	let (Ahead, Behind) = Handle.graph_ahead_behind(From, Onto).ok()?;

	Some(super::super::Model::Distance::Struct { Ahead, Behind, From, Onto })
}

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Report;
