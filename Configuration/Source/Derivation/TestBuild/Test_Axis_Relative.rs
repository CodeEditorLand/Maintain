//! # Derivation::TestBuild::Test_Axis_Relative: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Test_Axis_Relative` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Maintain's explicit test-build axis.
pub const Const: &str = "Element/Maintain/Configuration/Source/Build/Driver/CLI/Environment/Test_Build.rs";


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
