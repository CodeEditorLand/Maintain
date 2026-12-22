//! # Run::Profile::Config: the run settings of a profile
//!
//! ## Contract
//!
//! - `Struct`: the run settings of one profile with `HotReload`, `Watch`,
//!   `LiveReloadPort` and `Features`, serialized as `hot_reload`, `watch`,
//!   `live_reload_port` and `features`.
//! - `MUST` pin every serialized key with `#[serde(rename = ...)]` and default
//!   `HotReload` and `Watch` to `true` and `LiveReloadPort` to
//!   `Run::Fallback::DefaultLiveReloadPort::Const`.
//! - `MUST` accept every missing key by filling its serde default rather than
//!   failing (mechanism: `#[serde(default)]` and `Option`).
//!
//! ## Limits
//!
//! - Does not validate the port or resolve profile inheritance; it is the
//!   deserialized shape only.
//!
//! Implementation detail: `True` and `ReloadPort` are the two serde defaults
//! this struct's own fields read, and no other definition calls them.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Run::Fallback::DefaultLiveReloadPort::Const as DefaultLiveReloadPort;

/// The run settings of one profile.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {

	/// Whether hot reload is enabled.
	#[serde(rename = "hot_reload", default = "True")]
	pub HotReload:bool,

	/// Whether watch mode is enabled.
	#[serde(rename = "watch", default = "True")]
	pub Watch:bool,

	/// The port the live-reload client connects to.
	#[serde(rename = "live_reload_port", default = "ReloadPort")]
	pub LiveReloadPort:u16,

	/// The feature flags the profile turns on or off.
	#[serde(rename = "features", default)]
	pub Features:Option<HashMap<String, bool>>,
}

/// The default of the two switches: enabled.
fn True() -> bool { true }

/// The default live-reload port.
fn ReloadPort() -> u16 { DefaultLiveReloadPort }
