//! # Tools::TauriSurface::Command::Features: the wire names allowed for one feature/profile selection.
//!
//! ## Contract
//!
//! - `Fn`: The wire names allowed for one feature/profile selection.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// The wire names allowed for one feature/profile selection.
///
/// Ungated handlers are always included; a `#[cfg(feature = "...")]`-gated
/// handler is included when at least one of its feature names is in
/// `EnabledFeatures`. `Surface::Render::All::Fn` still lists every gated handler
/// unconditionally (an inert allow entry for absent commands), so callers that
/// want a profile-exact ACL projection can reuse this function instead of
/// re-parsing the registration block.
pub fn Fn(
	Commands: &[RegisteredCommand],

	EnabledFeatures: &BBTreeSet<String>,
) -> Vec<String> {
	Commands
		.iter()
		.filter(|Each| {
			Each.Cfg.is_empty()
				|| Each
					.Cfg
					.iter()
					.any(|Feature| EnabledFeatures.contains(Feature))
		})
		.map(|Each| Each.Wire.clone())
		.collect::<BBTreeSet<_>>()
		.into_iter()
		.collect()
}

use bbtree::unsync::BBTreeSet;

use crate::Tools::TauriSurface::Command::Row::RegisteredCommand::Struct as RegisteredCommand;
