//! # Repository::Upkeep::Mirror::Rebase::Branch::Patch: The branch that receives the work: our patches, replayed onto `Mirror`.

/// The branch that receives the work: our patches, replayed onto `Mirror`.
pub(crate) const Const:&str = "Integration";

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Report;
