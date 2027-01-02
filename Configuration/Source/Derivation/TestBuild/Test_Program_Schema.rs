//! # Derivation::TestBuild::Test_Program_Schema: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Test_Program_Schema` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Element-local test program declaration schema.
pub const Const: &str = "land.test.program.v1";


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
