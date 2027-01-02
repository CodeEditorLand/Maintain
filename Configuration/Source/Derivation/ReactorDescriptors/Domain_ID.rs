//! # Derivation::ReactorDescriptors::Domain_ID: one authored Reactor descriptor constant
//!
//! ## Contract
//!
//! - `Const`: the former `ReactorDescriptors::Domain_ID` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Stable domain id.
pub const Const: &str = "Maintain.ReactorDescriptors";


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
