//! # RunProfileModel::Config: the run settings of a profile
//!
//! ## Contract
//!
//! - `RunProfileModelConfiguration`: the run settings of one profile with `HotReload`, `Watch`,
//!   `LiveReloadPort` and `Features`, serialized as `hot_reload`, `watch`,
//!   `live_reload_port` and `features`.
//! - `MUST` pin every serialized key with `#[serde(rename = ...)]` and default
//!   `HotReload` and `Watch` to `true` and `LiveReloadPort` to
//!   `RunFallback::Port::DefaultLiveReloadPort::Const`.
//! - `MUST` accept every missing key by filling its serde default rather than
//!   failing (mechanism: `#[serde(default)]` and `Option`).
//!
//! ## Limits
//!
//! - Does not validate the port or resolve profile inheritance; it is the
//!   deserialized shape only.
//!
//! Implementation detail: `True::Fn` and `ReloadPort::Fn` are the two serde
//! defaults this struct's own fields read, and no other definition calls them.

pub mod ReloadPort;

pub mod True;

/// The run settings of one profile.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunProfileModelConfiguration {

	/// Whether hot reload is enabled.
	#[serde(rename = "hot_reload", default = "True::Fn")]
	pub HotReload: bool,

	/// Whether watch mode is enabled.
	#[serde(rename = "watch", default = "True::Fn")]
	pub Watch: bool,

	/// The port the live-reload client connects to.
	#[serde(rename = "live_reload_port", default = "ReloadPort::Fn")]
	pub LiveReloadPort: u16,

	/// The feature flags the profile turns on or off.
	#[serde(rename = "features", default)]
	pub Features: Option<BBTreeMap<String, bool>>,
}

use bbtree::unsync::BBTreeMap;

use serde::{Deserialize, Serialize};
