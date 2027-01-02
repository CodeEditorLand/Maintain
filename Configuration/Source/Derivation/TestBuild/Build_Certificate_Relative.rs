//! # Derivation::TestBuild::Build_Certificate_Relative: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Build_Certificate_Relative` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Build certificate path declared by the Rest build program (BuildOnly under
/// `<Target>`).
pub const Const: &str =
	"out/vs/land-test/test-build.certificate.json";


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
