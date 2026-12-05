
//! # Run::Profile::Config: the run settings of a profile
//!
//! ## What this is
//!
//! The run settings a profile may override: the hot-reload and watch
//! switches, the live-reload port, and the feature flags.
//!
//! ## What it refuses
//!
//! - A derived key: every field pins the shipped spelling.
//! - A zero port: the default is the shipped port.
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
fn True() -> bool {
	true
}

/// The default live-reload port.
fn ReloadPort() -> u16 {
	DefaultLiveReloadPort
}
