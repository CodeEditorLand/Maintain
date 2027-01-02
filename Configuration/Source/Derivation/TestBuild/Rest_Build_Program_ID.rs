//! # Derivation::TestBuild::Rest_Build_Program_ID: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Rest_Build_Program_ID` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Rest build-program id declared in its element-local test program manifest.
pub const Const: &str = "land.test.build.rest";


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
