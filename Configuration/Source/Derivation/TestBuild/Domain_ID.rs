//! # Derivation::TestBuild::Domain_ID: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Domain_ID` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Stable derivation domain id.
pub const Const: &str = "Maintain.TestBuildContract";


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
