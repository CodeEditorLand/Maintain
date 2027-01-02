//! # Derivation::ReactorDescriptors::Require_Projection: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Require_Projection` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Require one projected collector to call the single projection owner.
pub(super) fn Fn(
	Scan: &Source_Scan,

	Label: &str,

	Problems: &mut Vec<String>,
) {
	if !Scan.Calls.iter().any(|Call| {
		Call == "From_SurfaceDescriptor"
			|| Call.ends_with("::From_SurfaceDescriptor")
	}) {
		Problems.push(format!(
			"{Label}: does not call Projection::From_SurfaceDescriptor"
		));
	}

	if Scan.Descriptor_Literals > 0 {
		Problems.push(format!(
			"{Label}: constructs routing descriptors outside the single projection owner"
		));
	}
}


use super::Source_Scan::Struct as Source_Scan;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Hosted::Derivation::{
	Certificate,
	Context,
	Domain as Derivation_Domain,
	Error,
	Fingerprint,
	Severity,
};
