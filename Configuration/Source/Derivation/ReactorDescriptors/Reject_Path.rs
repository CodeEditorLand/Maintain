//! # Derivation::ReactorDescriptors::Reject_Path: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Reject_Path` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Refuse a duplicate fact table path in a projected collector.
pub(super) fn Fn(
	Scan: &Source_Scan,

	Label: &str,

	Name: &str,

	Problems: &mut Vec<String>,
) {
	if Scan.Paths.iter().any(|Path| Path_Last(Path) == Name) {
		Problems.push(format!(
			"{Label}: reads duplicate `{Name}` rows instead of canonical SurfaceDescriptor rows"
		));
	}
}


use super::Path_Last::Fn as Path_Last;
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
