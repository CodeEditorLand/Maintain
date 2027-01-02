//! # Tools::TauriSurface::Webview::Permission: the permission identifier for one plugin command.
//!
//! ## Contract
//!
//! - `Fn`: The permission identifier for one plugin command.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// The permission identifier for one plugin command.
pub(in crate::Tools::TauriSurface) fn Fn(
	Plugin: &str,
	Command: &str,
) -> String {
	let Kebab = Command.replace('_', "-");

	match CORE_PLUGINS.contains(&Plugin) {
		true => format!("core:{Plugin}:allow-{Kebab}"),

		false => format!("{Plugin}:allow-{Kebab}"),
	}
}

use crate::Tools::TauriSurface::Constant::Scan::CorePlugins::Const as CORE_PLUGINS;
