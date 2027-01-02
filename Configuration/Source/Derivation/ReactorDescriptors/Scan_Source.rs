//! # Derivation::ReactorDescriptors::Scan_Source: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Scan_Source` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Parse and scan one projection source.
pub(super) fn Fn(Label: &str, Source: &str) -> Result<Source_Scan, String> {
	let File =
		syn::parse_file(Source).map_err(|Why| format!("{Label}: {Why}"))?;

	let mut Scan = Source_Scan::default();

	syn::visit::Visit::visit_file(&mut Scan, &File);

	Ok(Scan)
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
