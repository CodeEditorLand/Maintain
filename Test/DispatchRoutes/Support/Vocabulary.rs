//! # Test::DispatchRoutes::Support::Vocabulary: Read the Store vocabulary module tree into a module-path -> wire map.

/// Read the Store vocabulary module tree rooted at `Root` into a
/// module-path -> wire map.
pub(crate) fn Fn(Root: &Path) -> Result<BBTreeMap<String, String>, String> {
	::DeriveHandler::Handler::Extract::Record::WireTable::Vocabulary(Root)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
