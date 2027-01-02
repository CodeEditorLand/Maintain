//! # Manual::Render::Nav: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Nav` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Prefix: &str) -> String {
	format!(
		"[Manual index]({Prefix}README.md) · [Profiles]({Prefix}Profiles/README.md) · [Flavors]({Prefix}Flavors/README.md) · [Shells]({Prefix}Shells/README.md) · [Presets]({Prefix}Presets.md) · [Reactor/Proactor]({Prefix}Reactor.md)"
	)
}
