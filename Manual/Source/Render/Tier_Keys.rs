//! # Manual::Render::Tier_Keys: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Tier_Keys` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Environment: &BBTreeMap<String, String>) -> Vec<String> {
	Environment.keys().filter(|Key| Key.starts_with("Tier")).cloned().collect()
}

use bbtree::unsync::BBTreeMap;
