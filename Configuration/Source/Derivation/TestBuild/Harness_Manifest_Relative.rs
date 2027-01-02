//! # Derivation::TestBuild::Harness_Manifest_Relative: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Harness_Manifest_Relative` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Rest's staged harness file list (the single harness asset list).
pub const Const: &str =
	"Element/Rest/Configuration/Source/Test/Stage/Harness.rs";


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
