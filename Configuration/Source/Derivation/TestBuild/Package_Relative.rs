//! # Derivation::TestBuild::Package_Relative: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Package_Relative` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Root package manifest holding the test-only devDependencies and scripts.
pub const Const: &str = "package.json";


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
