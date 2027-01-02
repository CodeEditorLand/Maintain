//! # Derivation::ReactorDescriptors::Regen_Command: one authored Reactor descriptor constant
//!
//! ## Contract
//!
//! - `Const`: the former `ReactorDescriptors::Regen_Command` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Regeneration/verification command recorded in the certificate.
pub const Const: &str = "cargo run -q -p Maintain -- Gate";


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
