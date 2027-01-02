//! # Derivation::TestBuild::Rest_Program_Source_Relative: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Rest_Program_Source_Relative` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Rest build-program source constants (declaration companion).
pub const Const: &str =
	"Element/Rest/Configuration/Source/Test/Build/Program.rs";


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
