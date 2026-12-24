//! # Repository::Upkeep::Mirror::Rebase::Branch::Mirror: The branch that is only ever read: a fork's mirror of its parent.

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use crate::Runtime::{Error::Result::Type, Report};

/// The branch that is only ever read: a fork's mirror of its parent.
pub(crate) const Const:&str = "Current";
