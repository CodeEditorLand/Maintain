//! # FeatureCore::Render::Digest_Of: one public FeatureCore projection renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Digest_Of` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// Digest of the core with `Digest` cleared (compact JSON, SHA-256).
///
/// # Errors
///
/// Returns a message when the core cannot be serialised.
pub fn Fn(Core: &Core) -> Result<String, String> {
	let mut Copy = Core.clone();

	Copy.Digest.clear();

	let Text = serde_json::to_string(&Copy)
		.map_err(|Cause| format!("feature core digest: {Cause}"))?;

	Ok(Hosted::Digest::Bytes::Fn(Text.as_bytes()))
}


use std::fmt::Write as _;
use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::FeatureCore::Model::{
	Core,
	FeatureDef,
	FeatureRow,
	FeatureSnapshot,
	Policy,
};

use super::super::{Contract, Resolve};
