//! # StateAuthority::Support::Policy::AdapterPolicyFile::Struct: authored SkyBridgeAdapters policy document

/// Authored SkyBridgeAdapters policy document shape the matrix reads.
#[derive(serde::Deserialize)]
pub(crate) struct Struct {
	pub(crate) Families: BBTreeMap<String, AdapterFamilyPolicy>,
}

use bbtree::unsync::BBTreeMap;

use crate::Support::Policy::AdapterFamilyPolicy::Struct::Struct as AdapterFamilyPolicy;
