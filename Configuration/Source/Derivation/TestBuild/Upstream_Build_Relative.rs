//! # Derivation::TestBuild::Upstream_Build_Relative: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Upstream_Build_Relative` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Rest-owned opt-in upstream test-stage build script.
pub const Const: &str =
	"Element/Rest/Test/Upstream/Build.ps1";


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
