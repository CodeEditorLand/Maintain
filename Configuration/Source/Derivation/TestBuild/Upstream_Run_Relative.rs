//! # Derivation::TestBuild::Upstream_Run_Relative: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Upstream_Run_Relative` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Rest-owned upstream test entry runner (delegates to shared `Script/Test`).
pub const Const: &str = "Element/Rest/Test/Upstream/Run.mjs";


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
