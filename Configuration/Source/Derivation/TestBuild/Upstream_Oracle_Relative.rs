//! # Derivation::TestBuild::Upstream_Oracle_Relative: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Upstream_Oracle_Relative` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Rest-owned opt-in Electron oracle entry.
pub const Const: &str =
	"Element/Rest/Test/Upstream/ElectronOracle.mjs";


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
