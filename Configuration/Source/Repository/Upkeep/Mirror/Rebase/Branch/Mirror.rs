//! # Repository::Upkeep::Mirror::Rebase::Branch::Mirror: The branch that is only ever read: a fork's mirror of its parent.

/// The branch that is only ever read: a fork's mirror of its parent.
pub(crate) const Const:&str = "Current";

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Report;
