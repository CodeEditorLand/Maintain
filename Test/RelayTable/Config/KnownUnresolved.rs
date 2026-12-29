//! # Test::RelayTable::Config::KnownUnresolved: The generated legacy keys MainContext does not declare.

/// The generated `MainThreadLegacyWireRows` keys MainContext does not declare.
///
/// All five are explicit legacy policy rows absent from the Rest protocol
/// facts (`Store::Contract::Proxy`/`Store::Contract::Schema` rows in
/// `Target/Knowledge.redb`) and from the compiled ext-host protocol (see the
/// module contract); they stay in `MainThreadLegacyWireRows` because their
/// wire mappings are valid Mountain routes, not because the generated upstream
/// table is expected to grow them.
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
