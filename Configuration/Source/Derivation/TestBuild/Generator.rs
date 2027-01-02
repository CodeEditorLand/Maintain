//! # Derivation::TestBuild::Generator: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Generator` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Producer recorded in the certificate and generation ledger.
pub const Const: &str = "Maintain TestBuildContract";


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
