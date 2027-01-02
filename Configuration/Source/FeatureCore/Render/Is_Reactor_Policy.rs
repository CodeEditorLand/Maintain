//! # FeatureCore::Render::Is_Reactor_Policy: one public FeatureCore projection renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Is_Reactor_Policy` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// Whether one feature row uses a reactor policy (helper for renderers).
pub fn Fn(Policy: Policy) -> bool {
	matches!(Policy, Policy::Reactor | Policy::ReactorUmbrella)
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
