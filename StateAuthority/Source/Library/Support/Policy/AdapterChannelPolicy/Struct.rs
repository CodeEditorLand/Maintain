//! # StateAuthority::Support::Policy::AdapterChannelPolicy::Struct: one authored SkyBridgeAdapters channel row

/// One authored SkyBridgeAdapters channel row.
#[derive(serde::Deserialize)]
pub(crate) struct Struct {
	pub(crate) Key: String,

	#[serde(default)]
	pub(crate) Channel: Option<String>,

	#[serde(default)]
	pub(crate) SkyEvent: Option<String>,
}
