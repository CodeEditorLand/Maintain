//! # Derivation::TestBuild::Domain_Version: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Domain_Version` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Derivation version; bump when the validated shape or emitted certificate
/// can change.
pub const Const: &str = "test-build-contract/1";


use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Hosted::{
	Certificate::Invariant,
	Derivation::{
		Artifact,
		Certificate,
		Context,
		Domain as DerivationDomain,
		Error,
		Finding,
		Fingerprint,
		Machine,
		Severity,
	},
};
