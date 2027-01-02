//! # Build::Resolution::Host::Resource_Key: the Tauri resource key of a repo-relative source address (relative to `Element/Mountain`, where `tauri.conf.json` lives)

/// The Tauri resource key of a repo-relative source address (relative to
/// `Element/Mountain`, where `tauri.conf.json` lives).
pub fn Fn(From: &str) -> String { Common::Bundle::ResourceKey::Fn(From) }

use crate::Build::Resolution::Host::Resolution::HostResolution as Resolution;
use self::Fn as Resource_Key;
