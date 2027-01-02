//! # Derivation::TestBuild::Harness_Dir_Relative: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Harness_Dir_Relative` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Sky harness source directory (the single harness asset tree).
pub const Const: &str =
	"Element/Sky/Source/Workbench/TestHarness";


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
