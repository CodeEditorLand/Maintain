//! # Repository::Upkeep::Mirror::Rebase::Branch::Patch: The branch that receives the work: our patches, replayed onto `Mirror`.

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use crate::Runtime::{Error::Result::Type, Report};

/// The branch that receives the work: our patches, replayed onto `Mirror`.
pub(crate) const Const:&str = "Integration";
