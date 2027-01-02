//! # Derivation::TestBuild::Cocoon_Program_Relative: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Cocoon_Program_Relative` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Cocoon-owned element-local test program declaration.
pub const Const: &str =
	"Element/Cocoon/Configuration/Test/Program.json";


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
