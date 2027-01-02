//! # StateAuthority::Support::Policy::AdapterFamilyPolicy::Struct: one authored SkyBridgeAdapters policy family

/// One authored SkyBridgeAdapters policy family.
#[derive(serde::Deserialize)]
pub(crate) struct Struct {
	#[serde(default)]
	pub(crate) Channels: Vec<AdapterChannelPolicy>,
}

use crate::Support::Policy::AdapterChannelPolicy::Struct::Struct as AdapterChannelPolicy;
