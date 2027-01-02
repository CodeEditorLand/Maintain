//! # StateAuthority::Support::Policy::AdapterPolicy::Struct: typed view of the authored SkyBridgeAdapters policy channel rows

/// Typed view of the authored SkyBridgeAdapters policy channel rows.
#[derive(Clone, Debug, Default)]
pub(crate) struct Struct {
	pub(crate) Families: BBTreeSet<String>,

	pub(crate) Channels: BBTreeMap<(String, String), String>,
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
