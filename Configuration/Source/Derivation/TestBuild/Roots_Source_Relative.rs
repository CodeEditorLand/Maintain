//! # Derivation::TestBuild::Roots_Source_Relative: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Roots_Source_Relative` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Rest's default upstream test root.
pub const Const: &str =
	"Element/Rest/Configuration/Source/Test/Gate/Roots.rs";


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
