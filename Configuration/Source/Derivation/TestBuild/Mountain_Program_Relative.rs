//! # Derivation::TestBuild::Mountain_Program_Relative: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Mountain_Program_Relative` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Mountain-owned element-local test program declaration.
pub const Const: &str =
	"Element/Mountain/Configuration/Test/Program.json";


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
