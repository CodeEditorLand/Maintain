//! # Derivation::ReactorDescriptors::Domain_Version: one authored Reactor descriptor constant
//!
//! ## Contract
//!
//! - `Const`: the former `ReactorDescriptors::Domain_Version` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Semantic version of the derivation output; bump when the derived inventory
/// or check set can change.
pub const Const: &str = "2";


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
