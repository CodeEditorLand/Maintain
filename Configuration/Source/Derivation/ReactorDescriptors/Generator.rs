//! # Derivation::ReactorDescriptors::Generator: one authored Reactor descriptor constant
//!
//! ## Contract
//!
//! - `Const`: the former `ReactorDescriptors::Generator` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Provenance generator name.
pub const Const: &str = "Maintain ReactorDescriptors";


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
