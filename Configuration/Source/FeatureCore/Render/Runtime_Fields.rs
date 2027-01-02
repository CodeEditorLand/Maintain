//! # FeatureCore::Render::Runtime_Fields: one helper leaf of the FeatureCore projection renderer
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Runtime_Fields` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// The shared active-path implementation and availability of one registry row.
pub(super) fn Fn(Owner: &str, ID: &str) -> (&'static str, &'static str) {
	match Registry_Row(Owner, ID) {
		Some(Row) => {
			(
				Resolve::Implementation_Of(Row),
				Resolve::Availability_Of(Row).Key(),
			)
		},

		None => ("", ""),
	}
}


use super::Registry_Row::Fn as Registry_Row;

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
