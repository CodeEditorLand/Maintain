//! # Derivation::TestBuild::Mountain_Run_Relative: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Mountain_Run_Relative` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Mountain-owned opt-in cargo test driver.
pub const Const: &str = "Element/Mountain/Test/Run.ps1";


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
