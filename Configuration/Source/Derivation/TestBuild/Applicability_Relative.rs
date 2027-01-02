//! # Derivation::TestBuild::Applicability_Relative: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Applicability_Relative` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Rest-owned declarative applicability overlay consumed by the Node lane.
pub const Const: &str =
	"Element/Rest/Test/Upstream/Applicability/land.json";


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
