//! # Test::RelayTable::Config::KnownUnresolved: The hand-authored keys the generated MainContext does not declare.

/// The hand-authored keys the generated MainContext does not declare.
///
/// All five are absent from Rest's `proxies.json`/`schemas.json` and from the
/// compiled ext-host protocol (see the module contract); they stay listed
/// because their wire mappings are valid Mountain routes, not because the
/// generated table is expected to grow them.
pub(crate) const Const:&[&str] = &[
	"MainThreadQuickOpenShape/$showInputBox",

	"MainThreadOutputServiceShape/$show",

	"MainThreadTerminalServiceShape/$resize",

	"MainThreadTextEditorsShape/$showTextDocument",

	"MainThreadWorkspaceShape/$saveAs",
];

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use LibraryMaintain::Derive::Relay;
